const HTML = `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <meta name="robots" content="noindex" />
    <title>API Reference | Reflekt Journal</title>
    <style>body { margin: 0; }</style>
  </head>
  <body>
    <redoc spec-url="/openapi.json"></redoc>
    <script type="module" src="https://cdn.jsdelivr.net/npm/redoc@3.3.0/bundles/redoc.standalone.js" integrity="sha384-Rfu16aiv7fZU3kQ8ylXhha2QJ0QpWkhSVC7wp2Ri8A2F2rY900eOn0XRsjnugbpa" crossorigin="anonymous"></script>
  </body>
</html>
`;

export function GET() {
  return new Response(HTML, {
    headers: { "content-type": "text/html; charset=utf-8" },
  });
}
