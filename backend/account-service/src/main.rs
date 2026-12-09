//! `DELETE /account`: permanently erase the signed-in user's data.
//!
//! The account to erase comes only from the verified token. Path parameters,
//! query strings and the request body are never read.

mod aws;
mod erase;

use aws_lambda_events::apigw::{ApiGatewayProxyRequest, ApiGatewayProxyResponse};
use aws_lambda_events::http::Method;
use erase::{erase_account, IdentityProvider, Owner, UserData};
use journal_common::{
    error_response, extract_tenant_context, get_dynamo_client, json_response,
    lambda_runtime::{run, service_fn, Error, LambdaEvent},
    serde_json::json,
    JournalError,
};

async fn handle<D: UserData, I: IdentityProvider>(
    request: ApiGatewayProxyRequest,
    data: &D,
    identity: &I,
) -> ApiGatewayProxyResponse {
    if request.http_method != Method::DELETE {
        return error_response(405, &JournalError::ValidationError("Use DELETE".into()));
    }

    let claims = match extract_tenant_context(&request.headers).await {
        Ok(claims) => claims,
        Err(_) => return error_response(401, &JournalError::AuthError("Unauthorized".into())),
    };
    if claims.sub.is_empty() || claims.tenant_id.is_empty() {
        return error_response(401, &JournalError::AuthError("Unauthorized".into()));
    }
    let owner = Owner {
        tenant_id: claims.tenant_id,
        user_id: claims.sub,
    };

    match erase_account(data, identity, &owner).await {
        Ok(()) => {
            tracing::info!("Account erased for user {}", owner.user_id);
            json_response(200, &json!({ "success": true }))
        }
        Err(failures) => {
            for failure in &failures {
                tracing::error!(
                    "Account erasure incomplete for user {}: {}: {}",
                    owner.user_id,
                    failure.area,
                    failure.reason
                );
            }
            let areas: Vec<_> = failures.iter().map(|f| f.area).collect();
            json_response(
                500,
                &json!({
                    "success": false,
                    "error": "Account deletion did not finish. It is safe to try again.",
                    "failed": areas,
                }),
            )
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .without_time()
        .init();

    let data = aws::DynamoData {
        client: get_dynamo_client().await,
        tables: aws::Tables::from_env()?,
        page_size: None,
    };
    let pool = match std::env::var("COGNITO_USER_POOL_ID") {
        Ok(pool_id) if !pool_id.is_empty() => {
            let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
            Some((
                aws_sdk_cognitoidentityprovider::Client::new(&config),
                pool_id,
            ))
        }
        _ => None,
    };
    let identity = aws::Cognito { pool };

    let (data, identity) = (&data, &identity);
    run(service_fn(
        move |event: LambdaEvent<ApiGatewayProxyRequest>| async move {
            Ok::<_, Error>(handle(event.payload, data, identity).await)
        },
    ))
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use erase::fake::{rows_for, FakeData, FakeIdentity};
    use erase::Store;
    use journal_common::{
        chrono,
        hmac::{Hmac, Mac},
        jwt::SignWithKey,
        sha2::Sha256,
        JwtClaims,
    };

    const SECRET: &str = "test-secret";

    fn token(sub: &str, secret: &str) -> String {
        let key = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        let now = chrono::Utc::now().timestamp();
        JwtClaims {
            sub: sub.into(),
            email: format!("{sub}@example.com"),
            tenant_id: "default".into(),
            iat: now,
            exp: now + 60,
            role: Some("user".into()),
        }
        .sign_with_key(&key)
        .unwrap()
    }

    fn request(authorization: Option<String>) -> ApiGatewayProxyRequest {
        std::env::set_var("JWT_SECRET", SECRET);
        let mut request = ApiGatewayProxyRequest {
            http_method: Method::DELETE,
            ..Default::default()
        };
        if let Some(value) = authorization {
            request
                .headers
                .insert("authorization", value.parse().unwrap());
        }
        request
    }

    fn data() -> FakeData {
        let mut rows = rows_for("alice", 3);
        rows.extend(rows_for("bob", 3));
        FakeData::new(rows, 2)
    }

    #[tokio::test]
    async fn identity_comes_from_the_token_not_the_request() {
        let data = data();
        let mut request = request(Some(format!("Bearer {}", token("alice", SECRET))));
        // Everything a caller controls points at someone else.
        request.path = Some("/account/bob".into());
        request.body = Some(r#"{"userId":"bob","user_id":"bob","sub":"bob"}"#.into());
        request
            .path_parameters
            .insert("userId".into(), "bob".into());

        let response = handle(request, &data, &FakeIdentity::default()).await;

        assert_eq!(response.status_code, 200);
        assert!(data.owners_left().iter().all(|(_, user)| user == "bob"));
        assert!(!data.owners_left().is_empty());
    }

    #[tokio::test]
    async fn rejects_missing_or_forged_tokens_without_deleting() {
        for authorization in [
            None,
            Some("Bearer not-a-token".to_string()),
            Some(format!("Bearer {}", token("alice", "wrong-secret"))),
        ] {
            let data = data();
            let before = data.owners_left();
            let response = handle(request(authorization), &data, &FakeIdentity::default()).await;
            assert_eq!(response.status_code, 401);
            assert_eq!(data.owners_left(), before);
        }
    }

    #[tokio::test]
    async fn partial_failure_is_not_reported_as_success() {
        let data = data();
        *data.fail_delete.lock().unwrap() = Some(Store::Settings);
        let request = request(Some(format!("Bearer {}", token("alice", SECRET))));

        let response = handle(request, &data, &FakeIdentity::default()).await;

        assert_eq!(response.status_code, 500);
        let body = format!("{:?}", response.body);
        assert!(body.contains("settings"), "{body}");
        // Internal error text stays in the logs.
        assert!(!body.contains("delete denied"), "{body}");
    }
}
