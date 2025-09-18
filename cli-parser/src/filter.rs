use crate::types::{LogCollection, LogEntry, LogLevel, LogConfig};
use chrono::{DateTime, Utc};
use std::collections::{HashMap, HashSet};

/// Advanced filtering engine for log entries
/// Demonstrates complex iterator chains, borrowing, and lifetimes
pub struct LogFilter<'a> {
    config: &'a LogConfig,
}

impl<'a> LogFilter<'a> {
    /// Create new filter with borrowed configuration
    /// Demonstrates lifetime parameter binding
    pub fn new(config: &'a LogConfig) -> Self {
        Self { config }
    }

    /// Apply all configured filters to a log collection
    /// Demonstrates iterator chaining and borrowing with lifetimes
    pub fn apply_filters(&self, collection: &'a LogCollection) -> FilteredEntries<'a> {
        let entries = collection.entries();
        
        FilteredEntries {
            entries: entries.iter(),
            config: self.config,
        }
    }

    /// Filter by log level with minimum threshold
    /// Demonstrates filtering with closure and borrowing
    pub fn filter_by_level<I>(&self, entries: I) -> impl Iterator<Item = &'a LogEntry> + 'a
    where
        I: Iterator<Item = &'a LogEntry> + 'a,
    {
        let min_level = self.config.min_level;
        entries.filter(move |entry| {
            min_level.map_or(true, |level| entry.level >= level)
        })
    }

    /// Filter by text search in message and component
    /// Demonstrates complex string matching with borrowed data
    pub fn filter_by_text<I>(&self, entries: I) -> impl Iterator<Item = &'a LogEntry> + 'a
    where
        I: Iterator<Item = &'a LogEntry> + 'a,
    {
        let search_text = self.config.search_text.as_ref();
        entries.filter(move |entry| {
            search_text.map_or(true, |text| {
                let text_lower = text.to_lowercase();
                entry.message().to_lowercase().contains(&text_lower) ||
                entry.component().map_or(false, |comp| comp.to_lowercase().contains(&text_lower))
            })
        })
    }

    /// Filter by date range
    /// Demonstrates Option handling and DateTime comparisons
    pub fn filter_by_date_range<I>(&self, entries: I) -> impl Iterator<Item = &'a LogEntry> + 'a
    where
        I: Iterator<Item = &'a LogEntry> + 'a,
    {
        let start_date = self.config.start_date;
        let end_date = self.config.end_date;
        
        entries.filter(move |entry| {
            let after_start = start_date.map_or(true, |start| entry.timestamp >= start);
            let before_end = end_date.map_or(true, |end| entry.timestamp <= end);
            after_start && before_end
        })
    }

    /// Filter by component name
    /// Demonstrates Option and string slice handling
    pub fn filter_by_component<I>(&self, entries: I) -> impl Iterator<Item = &'a LogEntry> + 'a
    where
        I: Iterator<Item = &'a LogEntry> + 'a,
    {
        let component_filter = self.config.component_filter.as_ref();
        entries.filter(move |entry| {
            component_filter.map_or(true, |filter| {
                entry.component().map_or(false, |comp| {
                    comp.to_lowercase().contains(&filter.to_lowercase())
                })
            })
        })
    }

    /// Apply limit to number of entries
    /// Demonstrates iterator take() method
    pub fn apply_limit<I>(&self, entries: I) -> impl Iterator<Item = &'a LogEntry> + 'a
    where
        I: Iterator<Item = &'a LogEntry> + 'a,
    {
        match self.config.max_entries {
            Some(limit) => entries.take(limit),
            None => entries.take(usize::MAX),
        }
    }
}

/// Iterator wrapper that applies all filters
/// Demonstrates custom iterator with lifetime parameters
pub struct FilteredEntries<'a> {
    entries: std::slice::Iter<'a, LogEntry>,
    config: &'a LogConfig,
}

impl<'a> Iterator for FilteredEntries<'a> {
    type Item = &'a LogEntry;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let entry = self.entries.next()?;
            
            // Apply all filters
            if self.matches_all_filters(entry) {
                return Some(entry);
            }
        }
    }
}

impl<'a> FilteredEntries<'a> {
    /// Check if an entry matches all configured filters
    /// Demonstrates multiple condition checking with borrowing
    fn matches_all_filters(&self, entry: &LogEntry) -> bool {
        // Level filter
        if let Some(min_level) = self.config.min_level {
            if entry.level < min_level {
                return false;
            }
        }

        // Text search filter
        if let Some(ref search_text) = self.config.search_text {
            if !entry.contains_text(search_text) {
                return false;
            }
        }

        // Date range filter
        if let Some(start_date) = self.config.start_date {
            if entry.timestamp < start_date {
                return false;
            }
        }

        if let Some(end_date) = self.config.end_date {
            if entry.timestamp > end_date {
                return false;
            }
        }

        // Component filter
        if let Some(ref component_filter) = self.config.component_filter {
            match entry.component() {
                Some(component) => {
                    if !component.to_lowercase().contains(&component_filter.to_lowercase()) {
                        return false;
                    }
                }
                None => return false,
            }
        }

        true
    }
}

/// Advanced filtering operations
/// Demonstrates complex data processing with borrowed data
pub struct AdvancedFilter;

impl AdvancedFilter {
    /// Find entries with similar patterns
    /// Demonstrates complex string processing and lifetime management
    pub fn find_similar_entries<'a>(
        entries: &'a [LogEntry],
        pattern: &str,
        similarity_threshold: f32,
    ) -> Vec<&'a LogEntry> {
        entries
            .iter()
            .filter(|entry| {
                Self::calculate_similarity(entry.message(), pattern) >= similarity_threshold
            })
            .collect()
    }

    /// Group entries by component
    /// Demonstrates HashMap creation with borrowed data and lifetimes
    pub fn group_by_component<'a>(
        entries: &'a [LogEntry],
    ) -> HashMap<Option<&'a str>, Vec<&'a LogEntry>> {
        let mut groups: HashMap<Option<&'a str>, Vec<&'a LogEntry>> = HashMap::new();
        
        for entry in entries {
            groups.entry(entry.component()).or_default().push(entry);
        }
        
        groups
    }

    /// Group entries by log level
    /// Demonstrates grouping with Copy types
    pub fn group_by_level<'a>(
        entries: &'a [LogEntry],
    ) -> HashMap<LogLevel, Vec<&'a LogEntry>> {
        let mut groups: HashMap<LogLevel, Vec<&'a LogEntry>> = HashMap::new();
        
        for entry in entries {
            groups.entry(entry.level).or_default().push(entry);
        }
        
        groups
    }

    /// Find time-based patterns (entries occurring around the same time)
    /// Demonstrates DateTime arithmetic and complex filtering
    pub fn find_time_clusters<'a>(
        entries: &'a [LogEntry],
        time_window_seconds: i64,
        min_cluster_size: usize,
    ) -> Vec<Vec<&'a LogEntry>> {
        let mut clusters = Vec::new();
        let mut used_indices = HashSet::new();

        for (i, entry) in entries.iter().enumerate() {
            if used_indices.contains(&i) {
                continue;
            }

            let mut cluster = vec![entry];
            used_indices.insert(i);

            // Find entries within time window
            for (j, other_entry) in entries.iter().enumerate().skip(i + 1) {
                if used_indices.contains(&j) {
                    continue;
                }

                let time_diff = (other_entry.timestamp - entry.timestamp).num_seconds().abs();
                if time_diff <= time_window_seconds {
                    cluster.push(other_entry);
                    used_indices.insert(j);
                }
            }

            if cluster.len() >= min_cluster_size {
                clusters.push(cluster);
            }
        }

        clusters
    }

    /// Find anomalous entries (entries that appear infrequently)
    /// Demonstrates frequency analysis with borrowed data
    pub fn find_anomalies<'a>(
        entries: &'a [LogEntry],
        frequency_threshold: f32,
    ) -> Vec<&'a LogEntry> {
        let total_entries = entries.len() as f32;
        let mut message_counts: HashMap<String, usize> = HashMap::new();

        // Count message patterns (first 50 characters for grouping)
        for entry in entries {
            let message_key = if entry.message().len() > 50 {
                entry.message()[..50].to_string()
            } else {
                entry.message().to_string()
            };
            *message_counts.entry(message_key).or_insert(0) += 1;
        }

        // Find entries with low frequency
        entries
            .iter()
            .filter(|entry| {
                let message_key = if entry.message().len() > 50 {
                    entry.message()[..50].to_string()
                } else {
                    entry.message().to_string()
                };
                
                if let Some(&count) = message_counts.get(&message_key) {
                    (count as f32 / total_entries) < frequency_threshold
                } else {
                    true
                }
            })
            .collect()
    }

    /// Extract unique error patterns
    /// Demonstrates HashSet usage with borrowed data
    pub fn extract_error_patterns<'a>(
        entries: &'a [LogEntry],
    ) -> HashSet<&'a str> {
        entries
            .iter()
            .filter(|entry| matches!(entry.level, LogLevel::Error | LogLevel::Fatal))
            .map(|entry| entry.message())
            .collect()
    }

    /// Calculate simple string similarity (Jaccard similarity on words)
    /// Demonstrates string processing and mathematical operations
    fn calculate_similarity(text1: &str, text2: &str) -> f32 {
        let words1: HashSet<&str> = text1.split_whitespace().collect();
        let words2: HashSet<&str> = text2.split_whitespace().collect();

        let intersection_size = words1.intersection(&words2).count();
        let union_size = words1.union(&words2).count();

        if union_size == 0 {
            0.0
        } else {
            intersection_size as f32 / union_size as f32
        }
    }
}

/// Chain multiple filters together
/// Demonstrates builder pattern with lifetime parameters
pub struct FilterChain<'a> {
    config: &'a LogConfig,
    entries: Vec<&'a LogEntry>,
}

impl<'a> FilterChain<'a> {
    /// Create new filter chain from collection
    pub fn new(collection: &'a LogCollection, config: &'a LogConfig) -> Self {
        Self {
            config,
            entries: collection.entries().iter().collect(),
        }
    }

    /// Apply level filter
    pub fn level_filter(mut self) -> Self {
        if let Some(min_level) = self.config.min_level {
            self.entries.retain(|entry| entry.level >= min_level);
        }
        self
    }

    /// Apply text search filter
    pub fn text_filter(mut self) -> Self {
        if let Some(ref search_text) = self.config.search_text {
            self.entries.retain(|entry| entry.contains_text(search_text));
        }
        self
    }

    /// Apply date range filter
    pub fn date_range_filter(mut self) -> Self {
        self.entries.retain(|entry| {
            let after_start = self.config.start_date.map_or(true, |start| entry.timestamp >= start);
            let before_end = self.config.end_date.map_or(true, |end| entry.timestamp <= end);
            after_start && before_end
        });
        self
    }

    /// Apply component filter
    pub fn component_filter(mut self) -> Self {
        if let Some(ref component_filter) = self.config.component_filter {
            self.entries.retain(|entry| {
                entry.component().map_or(false, |comp| {
                    comp.to_lowercase().contains(&component_filter.to_lowercase())
                })
            });
        }
        self
    }

    /// Apply limit
    pub fn limit_filter(mut self) -> Self {
        if let Some(max_entries) = self.config.max_entries {
            self.entries.truncate(max_entries);
        }
        self
    }

    /// Get filtered entries
    pub fn collect(self) -> Vec<&'a LogEntry> {
        self.entries
    }

    /// Count filtered entries without collecting
    pub fn count(self) -> usize {
        self.entries.len()
    }

    /// Check if any entries remain after filtering
    pub fn is_empty(self) -> bool {
        self.entries.is_empty()
    }
}

/// Statistics for filtered results
/// Demonstrates aggregate calculations with borrowed data
pub struct FilterStats<'a> {
    entries: &'a [&'a LogEntry],
}

impl<'a> FilterStats<'a> {
    pub fn new(entries: &'a [&'a LogEntry]) -> Self {
        Self { entries }
    }

    /// Calculate level distribution
    pub fn level_distribution(&self) -> HashMap<LogLevel, usize> {
        let mut distribution = HashMap::new();
        for entry in self.entries {
            *distribution.entry(entry.level).or_insert(0) += 1;
        }
        distribution
    }

    /// Find time range of entries
    pub fn time_range(&self) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
        if self.entries.is_empty() {
            return None;
        }

        let mut min_time = self.entries[0].timestamp;
        let mut max_time = self.entries[0].timestamp;

        for entry in self.entries {
            if entry.timestamp < min_time {
                min_time = entry.timestamp;
            }
            if entry.timestamp > max_time {
                max_time = entry.timestamp;
            }
        }

        Some((min_time, max_time))
    }

    /// Get unique components
    pub fn unique_components(&self) -> HashSet<&str> {
        self.entries
            .iter()
            .filter_map(|entry| entry.component())
            .collect()
    }

    /// Calculate average message length
    pub fn average_message_length(&self) -> f64 {
        if self.entries.is_empty() {
            return 0.0;
        }

        let total_length: usize = self.entries
            .iter()
            .map(|entry| entry.message().len())
            .sum();

        total_length as f64 / self.entries.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::LogEntry;
    use chrono::Utc;

    #[test]
    fn test_filter_by_level() {
        let mut collection = LogCollection::new();
        collection.add_entry(LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Info message".to_string(),
            "raw".to_string(),
        ));
        collection.add_entry(LogEntry::new(
            Utc::now(),
            LogLevel::Error,
            "Error message".to_string(),
            "raw".to_string(),
        ));

        let config = LogConfig::new().with_min_level(LogLevel::Error);
        let filter = LogFilter::new(&config);
        let filtered: Vec<_> = filter.apply_filters(&collection).collect();

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].level, LogLevel::Error);
    }

    #[test]
    fn test_group_by_component() {
        let entries = vec![
            LogEntry::new(Utc::now(), LogLevel::Info, "msg1".to_string(), "raw".to_string())
                .with_component("web".to_string()),
            LogEntry::new(Utc::now(), LogLevel::Error, "msg2".to_string(), "raw".to_string())
                .with_component("db".to_string()),
            LogEntry::new(Utc::now(), LogLevel::Info, "msg3".to_string(), "raw".to_string())
                .with_component("web".to_string()),
        ];

        let groups = AdvancedFilter::group_by_component(&entries);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[&Some("web")].len(), 2);
        assert_eq!(groups[&Some("db")].len(), 1);
    }

    #[test]
    fn test_similarity_calculation() {
        let similarity = AdvancedFilter::calculate_similarity(
            "database connection failed",
            "database connection error",
        );
        println!("Similarity: {}", similarity);
        // The Jaccard index for these strings is 2/4 = 0.5
        // Words in "database connection failed": ["database", "connection", "failed"]
        // Words in "database connection error": ["database", "connection", "error"]
        // Intersection: ["database", "connection"] = 2 words
        // Union: ["database", "connection", "failed", "error"] = 4 words
        // Jaccard = 2/4 = 0.5
        assert_eq!(similarity, 0.5);
        assert!(similarity < 1.0);
    }

    #[test]
    fn test_filter_chain() {
        let mut collection = LogCollection::new();
        collection.add_entry(LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "test message".to_string(),
            "raw".to_string(),
        ));
        collection.add_entry(LogEntry::new(
            Utc::now(),
            LogLevel::Error,
            "error message".to_string(),
            "raw".to_string(),
        ));

        let config = LogConfig::new()
            .with_min_level(LogLevel::Info)
            .with_search_text("test".to_string());

        let filtered = FilterChain::new(&collection, &config)
            .level_filter()
            .text_filter()
            .collect();

        assert_eq!(filtered.len(), 1);
        assert!(filtered[0].message().contains("test"));
    }
}