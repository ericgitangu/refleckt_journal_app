import React from 'react';
import { Skeleton } from "../ui/skeleton";

/** The body of `GET /api/entries/{id}/insights`. Empty fields are omitted. */
export interface EntryInsightsData {
  sentiment?: string;
  sentiment_score?: number;
  keywords?: string[];
  suggested_categories?: string[];
  insights?: string;
  reflections?: string;
  provider?: string;
}

interface InsightsPanelProps {
  insights?: EntryInsightsData | null;
  isLoading?: boolean;
}

const capitalize = (value: string) => value.charAt(0).toUpperCase() + value.slice(1);

export default function InsightsPanel({ insights, isLoading }: InsightsPanelProps) {
  if (isLoading) {
    return <Skeleton className="h-64 w-full" />;
  }

  if (!insights) {
    return (
      <div className="p-4 bg-gray-50 rounded-lg border border-gray-100">
        <h3 className="text-sm font-medium text-gray-700">AI Insights</h3>
        <p className="mt-2 text-sm text-gray-600">
          No insights available for this entry yet.
        </p>
      </div>
    );
  }

  const {
    sentiment = 'neutral',
    sentiment_score: score,
    keywords = [],
    suggested_categories: categories = [],
    provider,
  } = insights;

  // Determine sentiment color
  const sentimentColor = 
    sentiment === 'positive' ? 'text-green-700' :
    sentiment === 'negative' ? 'text-red-700' :
    'text-gray-700';

  return (
    <div className="p-4 bg-white rounded-lg shadow-sm border border-gray-200">
      <h3 className="text-lg font-semibold mb-4">AI Insights</h3>
      
      <div className="space-y-4">
        {/* Sentiment */}
        <div>
          <h4 className="text-xs uppercase tracking-wide text-gray-500">Sentiment</h4>
          <p className={`text-sm font-medium mt-1 ${sentimentColor}`}>
            {capitalize(sentiment)}
            {score !== undefined && (
              <span className="ml-1 text-xs">
                ({score > 0 ? '+' : ''}{score.toFixed(2)})
              </span>
            )}
          </p>
        </div>

        {/* Keywords */}
        {keywords.length > 0 && (
          <div>
            <h4 className="text-xs uppercase tracking-wide text-gray-500">Keywords</h4>
            <div className="flex flex-wrap gap-1 mt-1">
              {keywords.map((keyword, index) => (
                <span 
                  key={index}
                  className="px-2 py-0.5 text-xs bg-blue-50 text-blue-700 rounded-full"
                >
                  {keyword}
                </span>
              ))}
            </div>
          </div>
        )}

        {/* Suggested Categories */}
        {categories.length > 0 && (
          <div>
            <h4 className="text-xs uppercase tracking-wide text-gray-500">Suggested Categories</h4>
            <div className="flex flex-wrap gap-1 mt-1">
              {categories.map((category, index) => (
                <span 
                  key={index}
                  className="px-2 py-0.5 text-xs bg-purple-50 text-purple-700 rounded-full"
                >
                  {category}
                </span>
              ))}
            </div>
          </div>
        )}

        {/* Insights */}
        {insights.insights && (
          <div>
            <h4 className="text-xs uppercase tracking-wide text-gray-500">Insight</h4>
            <p className="text-sm text-gray-700 mt-1">{insights.insights}</p>
          </div>
        )}

        {/* Reflective Question */}
        {insights.reflections && (
          <div>
            <h4 className="text-xs uppercase tracking-wide text-gray-500">Reflective Question</h4>
            <p className="text-sm italic text-gray-700 mt-1">{insights.reflections}</p>
          </div>
        )}

        {/* Provider Attribution */}
        {provider && (
          <div className="pt-2 border-t border-gray-100">
            <p className="text-xs text-gray-400">Analysis by {capitalize(provider)}</p>
          </div>
        )}
      </div>
    </div>
  );
}
