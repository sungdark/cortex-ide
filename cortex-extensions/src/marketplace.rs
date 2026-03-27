//! Extension marketplace module
//!
//! Provides marketplace listing, search, and installation status management.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A marketplace extension listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionListing {
    /// Unique identifier
    pub id: String,
    /// Display name
    pub name: String,
    /// Semantic version
    pub version: String,
    /// Author name
    pub author: String,
    /// Short description
    pub description: String,
    /// Total downloads
    pub downloads: u64,
    /// Rating (0.0 to 5.0)
    pub rating: f32,
    /// Number of ratings
    pub rating_count: u32,
    /// Extension categories
    pub categories: Vec<String>,
    /// Keywords for search
    pub keywords: Vec<String>,
    /// Icon URL
    pub icon_url: Option<String>,
    /// Repository URL
    pub repository_url: Option<String>,
    /// License identifier
    pub license: Option<String>,
    /// Whether this extension is featured
    pub is_featured: bool,
    /// Last updated timestamp (ISO 8601)
    pub updated_at: Option<String>,
}

impl Default for ExtensionListing {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            version: String::new(),
            author: String::new(),
            description: String::new(),
            downloads: 0,
            rating: 0.0,
            rating_count: 0,
            categories: Vec::new(),
            keywords: Vec::new(),
            icon_url: None,
            repository_url: None,
            license: None,
            is_featured: false,
            updated_at: None,
        }
    }
}

impl ExtensionListing {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn with_author(mut self, author: impl Into<String>) -> Self {
        self.author = author.into();
        self
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = desc.into();
        self
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    pub fn with_downloads(mut self, downloads: u64) -> Self {
        self.downloads = downloads;
        self
    }

    pub fn with_rating(mut self, rating: f32, count: u32) -> Self {
        self.rating = rating.max(0.0).min(5.0);
        self.rating_count = count;
        self
    }

    pub fn add_category(mut self, category: impl Into<String>) -> Self {
        self.categories.push(category.into());
        self
    }

    pub fn add_keyword(mut self, keyword: impl Into<String>) -> Self {
        self.keywords.push(keyword.into());
        self
    }

    pub fn matches_search(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.name.to_lowercase().contains(&query_lower)
            || self.description.to_lowercase().contains(&query_lower)
            || self.author.to_lowercase().contains(&query_lower)
            || self
                .categories
                .iter()
                .any(|c| c.to_lowercase().contains(&query_lower))
            || self
                .keywords
                .iter()
                .any(|k| k.to_lowercase().contains(&query_lower))
    }
}

/// Sort order for marketplace listings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortOrder {
    MostPopular,
    TopRated,
    RecentlyUpdated,
    Newest,
    Alphabetical,
}

impl Default for SortOrder {
    fn default() -> Self {
        Self::MostPopular
    }
}

/// Marketplace state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketplaceState {
    /// All available listings
    pub listings: Vec<ExtensionListing>,
    /// Current search query
    pub search_query: String,
    /// Installed extension IDs
    pub installed_ids: HashSet<String>,
    /// Current sort order
    pub sort_order: SortOrder,
    /// Selected category filter
    pub category_filter: Option<String>,
    /// Whether marketplace is loading
    pub is_loading: bool,
    /// Last refresh timestamp
    pub last_refresh: Option<String>,
    /// Available categories
    pub categories: Vec<String>,
}

impl Default for MarketplaceState {
    fn default() -> Self {
        Self::new()
    }
}

impl MarketplaceState {
    pub fn new() -> Self {
        Self {
            listings: Vec::new(),
            search_query: String::new(),
            installed_ids: HashSet::new(),
            sort_order: SortOrder::default(),
            category_filter: None,
            is_loading: false,
            last_refresh: None,
            categories: Vec::new(),
        }
    }

    pub fn with_listings(mut self, listings: Vec<ExtensionListing>) -> Self {
        self.listings = listings;
        self
    }

    pub fn set_installed(mut self, ids: Vec<String>) -> Self {
        self.installed_ids = ids.into_iter().collect();
        self
    }

    pub fn set_search_query(&mut self, query: impl Into<String>) {
        self.search_query = query.into();
    }

    pub fn set_sort_order(&mut self, order: SortOrder) {
        self.sort_order = order;
    }

    pub fn set_category_filter(&mut self, category: Option<String>) {
        self.category_filter = category;
    }

    pub fn mark_installed(&mut self, id: impl Into<String>) {
        self.installed_ids.insert(id.into());
    }

    pub fn mark_uninstalled(&mut self, id: &str) {
        self.installed_ids.remove(id);
    }

    pub fn is_installed(&self, id: &str) -> bool {
        self.installed_ids.contains(id)
    }

    pub fn get_listing(&self, id: &str) -> Option<&ExtensionListing> {
        self.listings.iter().find(|l| l.id == id)
    }

    pub fn refresh(&mut self) {
        self.is_loading = true;
    }

    pub fn complete_refresh(&mut self, timestamp: impl Into<String>) {
        self.is_loading = false;
        self.last_refresh = Some(timestamp.into());
    }

    pub fn filtered_listings(&self) -> Vec<&ExtensionListing> {
        let mut results: Vec<&ExtensionListing> = self.listings.iter().collect();

        if !self.search_query.is_empty() {
            results.retain(|l| l.matches_search(&self.search_query));
        }

        if let Some(ref category) = self.category_filter {
            results.retain(|l| l.categories.contains(category));
        }

        results.sort_by(|a, b| match self.sort_order {
            SortOrder::MostPopular => b.downloads.cmp(&a.downloads),
            SortOrder::TopRated => {
                let rating_cmp = b
                    .rating
                    .partial_cmp(&a.rating)
                    .unwrap_or(std::cmp::Ordering::Equal);
                if rating_cmp == std::cmp::Ordering::Equal {
                    b.rating_count.cmp(&a.rating_count)
                } else {
                    rating_cmp
                }
            }
            SortOrder::RecentlyUpdated => b.updated_at.cmp(&a.updated_at),
            SortOrder::Newest => b.updated_at.cmp(&a.updated_at),
            SortOrder::Alphabetical => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });

        results
    }

    pub fn featured_listings(&self) -> Vec<&ExtensionListing> {
        self.listings.iter().filter(|l| l.is_featured).collect()
    }

    pub fn extract_categories(&mut self) {
        let mut cats: HashSet<String> = HashSet::new();
        for listing in &self.listings {
            for cat in &listing.categories {
                cats.insert(cat.clone());
            }
        }
        self.categories = cats.into_iter().collect();
        self.categories.sort();
    }

    pub fn search(&self, query: &str) -> Vec<&ExtensionListing> {
        if query.is_empty() {
            return self.filtered_listings();
        }
        self.listings
            .iter()
            .filter(|l| l.matches_search(query))
            .collect()
    }

    pub fn by_author(&self, author: &str) -> Vec<&ExtensionListing> {
        self.listings
            .iter()
            .filter(|l| l.author.to_lowercase() == author.to_lowercase())
            .collect()
    }

    pub fn update_listing(&mut self, listing: ExtensionListing) {
        if let Some(existing) = self.listings.iter_mut().find(|l| l.id == listing.id) {
            *existing = listing;
        } else {
            self.listings.push(listing);
        }
    }

    pub fn remove_listing(&mut self, id: &str) {
        self.listings.retain(|l| l.id != id);
    }

    pub fn listing_count(&self) -> usize {
        self.listings.len()
    }

    pub fn installed_count(&self) -> usize {
        self.installed_ids.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_listing(id: &str, name: &str) -> ExtensionListing {
        ExtensionListing::new(id, name)
            .with_author("Test Author")
            .with_description("Test description")
            .with_version("1.0.0")
            .with_downloads(100)
            .with_rating(4.5, 10)
    }

    #[test]
    fn test_listing_creation() {
        let listing = create_test_listing("test.ext", "Test Extension");
        assert_eq!(listing.id, "test.ext");
        assert_eq!(listing.name, "Test Extension");
        assert_eq!(listing.downloads, 100);
        assert!((listing.rating - 4.5).abs() < 0.01);
    }

    #[test]
    fn test_listing_matches_search() {
        let listing = create_test_listing("test.ext", "Python Linter")
            .add_category("linting")
            .add_keyword("python");

        assert!(listing.matches_search("python"));
        assert!(listing.matches_search("linter"));
        assert!(listing.matches_search("test author"));
        assert!(listing.matches_search("linting"));
        assert!(!listing.matches_search("javascript"));
    }

    #[test]
    fn test_listing_rating_bounds() {
        let listing = ExtensionListing::new("test", "Test").with_rating(10.0, 5);
        assert!(listing.rating <= 5.0);

        let listing = ExtensionListing::new("test", "Test").with_rating(-1.0, 5);
        assert!(listing.rating >= 0.0);
    }

    #[test]
    fn test_marketplace_state_creation() {
        let state = MarketplaceState::new();
        assert!(state.listings.is_empty());
        assert!(state.installed_ids.is_empty());
        assert!(!state.is_loading);
    }

    #[test]
    fn test_marketplace_install_status() {
        let mut state = MarketplaceState::new();

        state.mark_installed("test.ext");
        assert!(state.is_installed("test.ext"));

        state.mark_uninstalled("test.ext");
        assert!(!state.is_installed("test.ext"));
    }

    #[test]
    fn test_marketplace_filtered_listings() {
        let mut state = MarketplaceState::new();
        state.listings.push(create_test_listing("ext1", "Python"));
        state
            .listings
            .push(create_test_listing("ext2", "JavaScript"));
        state.listings.push(
            ExtensionListing::new("ext3", "Featured")
                .with_downloads(1000)
                .with_rating(5.0, 50),
        );
        state.listings.last_mut().unwrap().is_featured = true;

        state.sort_order = SortOrder::MostPopular;
        let filtered = state.filtered_listings();
        assert_eq!(filtered.len(), 3);
    }

    #[test]
    fn test_marketplace_search() {
        let mut state = MarketplaceState::new();
        state
            .listings
            .push(ExtensionListing::new("py.ext", "Python Tools").add_keyword("python"));
        state
            .listings
            .push(ExtensionListing::new("js.ext", "JavaScript Tools").add_keyword("javascript"));

        let results = state.search("python");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "py.ext");
    }

    #[test]
    fn test_marketplace_by_author() {
        let mut state = MarketplaceState::new();
        state
            .listings
            .push(ExtensionListing::new("ext1", "Ext1").with_author("Alice"));
        state
            .listings
            .push(ExtensionListing::new("ext2", "Ext2").with_author("Bob"));
        state
            .listings
            .push(ExtensionListing::new("ext3", "Ext3").with_author("Alice"));

        let alice_exts = state.by_author("Alice");
        assert_eq!(alice_exts.len(), 2);
    }

    #[test]
    fn test_marketplace_featured() {
        let mut state = MarketplaceState::new();
        state.listings.push(ExtensionListing::new("ext1", "Ext1"));
        state.listings.push({
            let mut l = ExtensionListing::new("ext2", "Ext2");
            l.is_featured = true;
            l
        });

        let featured = state.featured_listings();
        assert_eq!(featured.len(), 1);
        assert_eq!(featured[0].id, "ext2");
    }

    #[test]
    fn test_marketplace_categories() {
        let mut state = MarketplaceState::new();
        state
            .listings
            .push(ExtensionListing::new("ext1", "Ext1").add_category("linting"));
        state.listings.push(
            ExtensionListing::new("ext2", "Ext2")
                .add_category("linting")
                .add_category("debugging"),
        );

        state.extract_categories();
        assert!(state.categories.contains(&"linting".to_string()));
        assert!(state.categories.contains(&"debugging".to_string()));
    }

    #[test]
    fn test_marketplace_sort_order() {
        let mut state = MarketplaceState::new();
        state.listings.push(
            ExtensionListing::new("a", "A")
                .with_downloads(100)
                .with_rating(4.0, 10),
        );
        state.listings.push(
            ExtensionListing::new("b", "B")
                .with_downloads(200)
                .with_rating(3.0, 5),
        );

        state.sort_order = SortOrder::MostPopular;
        let sorted = state.filtered_listings();
        assert_eq!(sorted[0].id, "b");

        state.sort_order = SortOrder::TopRated;
        let sorted = state.filtered_listings();
        assert_eq!(sorted[0].id, "a");
    }

    #[test]
    fn test_marketplace_update_listing() {
        let mut state = MarketplaceState::new();
        state
            .listings
            .push(ExtensionListing::new("test", "Old Name").with_version("1.0.0"));

        state.update_listing(ExtensionListing::new("test", "New Name").with_version("2.0.0"));

        assert_eq!(state.listings.len(), 1);
        assert_eq!(state.get_listing("test").unwrap().name, "New Name");
        assert_eq!(state.get_listing("test").unwrap().version, "2.0.0");
    }

    #[test]
    fn test_marketplace_remove_listing() {
        let mut state = MarketplaceState::new();
        state.listings.push(ExtensionListing::new("test", "Test"));

        state.remove_listing("test");
        assert!(state.listings.is_empty());
    }
}
