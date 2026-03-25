//! Prompt templates module
//!
//! Provides prompt templates and library management for AI chat.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Category for organizing prompts
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PromptCategory {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub icon: Option<String>,
}

impl PromptCategory {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            icon: None,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl Default for PromptCategory {
    fn default() -> Self {
        Self::new("general", "General")
    }
}

/// A prompt template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    pub name: String,
    pub template: String,
    pub category: String,
    pub description: Option<String>,
    pub variables: Vec<String>,
    pub tags: Vec<String>,
    pub is_builtin: bool,
    pub is_favorite: bool,
    pub usage_count: u32,
}

impl Default for PromptTemplate {
    fn default() -> Self {
        Self::new()
    }
}

use std::sync::atomic::{AtomicU64, Ordering};
static PROMPT_COUNTER: AtomicU64 = AtomicU64::new(0);

impl PromptTemplate {
    pub fn new() -> Self {
        Self {
            id: Self::generate_id(),
            name: String::new(),
            template: String::new(),
            category: "general".to_string(),
            description: None,
            variables: Vec::new(),
            tags: Vec::new(),
            is_builtin: false,
            is_favorite: false,
            usage_count: 0,
        }
    }

    fn generate_id() -> String {
        let counter = PROMPT_COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("prompt_{}", counter)
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn with_template(mut self, template: impl Into<String>) -> Self {
        let tmpl = template.into();
        self.variables = Self::extract_variables(&tmpl);
        self.template = tmpl;
        self
    }

    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = category.into();
        self
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn add_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    pub fn builtin(mut self) -> Self {
        self.is_builtin = true;
        self
    }

    fn extract_variables(template: &str) -> Vec<String> {
        let mut vars = Vec::new();
        let mut chars = template.chars().peekable();
        
        while let Some(c) = chars.next() {
            if c == '{' {
                let mut var_name = String::new();
                while let Some(&next) = chars.peek() {
                    if next == '}' {
                        chars.next();
                        if !var_name.is_empty() {
                            vars.push(var_name.clone());
                        }
                        break;
                    } else if next == ' ' {
                        break;
                    } else {
                        var_name.push(next);
                        chars.next();
                    }
                }
            }
        }
        
        vars.sort();
        vars.dedup();
        vars
    }

    pub fn render(&self, values: &HashMap<String, String>) -> String {
        let mut result = self.template.clone();
        for var in &self.variables {
            if let Some(value) = values.get(var) {
                result = result.replace(&format!("{{{}}}", var), value);
            }
        }
        result
    }

    pub fn render_with_defaults(&self) -> String {
        let empty: HashMap<String, String> = HashMap::new();
        self.render(&empty)
    }

    pub fn increment_usage(&mut self) {
        self.usage_count += 1;
    }

    pub fn toggle_favorite(&mut self) {
        self.is_favorite = !self.is_favorite;
    }

    pub fn has_variables(&self) -> bool {
        !self.variables.is_empty()
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.name.to_lowercase().contains(&query_lower)
            || self.description.as_ref().map(|d| d.to_lowercase().contains(&query_lower)).unwrap_or(false)
            || self.tags.iter().any(|t| t.to_lowercase().contains(&query_lower))
    }
}

/// Prompt library state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptLibrary {
    pub templates: HashMap<String, PromptTemplate>,
    pub categories: HashMap<String, PromptCategory>,
    pub favorites: Vec<String>,
    pub recent: Vec<String>,
    pub filter: Option<String>,
    pub category_filter: Option<String>,
}

impl Default for PromptLibrary {
    fn default() -> Self {
        Self::new()
    }
}

impl PromptLibrary {
    pub fn new() -> Self {
        let mut lib = Self {
            templates: HashMap::new(),
            categories: HashMap::new(),
            favorites: Vec::new(),
            recent: Vec::new(),
            filter: None,
            category_filter: None,
        };
        lib.add_default_categories();
        lib.add_default_templates();
        lib
    }

    fn add_default_categories(&mut self) {
        let categories = vec![
            PromptCategory::new("general", "General").with_description("General purpose prompts"),
            PromptCategory::new("code", "Code").with_description("Code generation and editing"),
            PromptCategory::new("writing", "Writing").with_description("Writing assistance"),
            PromptCategory::new("analysis", "Analysis").with_description("Analysis and review"),
            PromptCategory::new("debug", "Debugging").with_description("Bug fixing and debugging"),
        ];
        
        for cat in categories {
            self.categories.insert(cat.id.clone(), cat);
        }
    }

    fn add_default_templates(&mut self) {
        let templates = vec![
            PromptTemplate::new()
                .with_name("Explain Code")
                .with_template("Explain the following code:\n\n{code}")
                .with_category("code")
                .with_description("Explain what a piece of code does")
                .builtin(),
            
            PromptTemplate::new()
                .with_name("Fix Bug")
                .with_template("Fix the following bug:\n\n{bug_description}\n\nCode:\n{code}")
                .with_category("debug")
                .with_description("Help fix a bug in your code")
                .builtin(),
            
            PromptTemplate::new()
                .with_name("Generate Tests")
                .with_template("Generate unit tests for:\n\n{code}")
                .with_category("code")
                .with_description("Generate unit tests for code")
                .builtin(),
            
            PromptTemplate::new()
                .with_name("Refactor")
                .with_template("Refactor the following code to improve {goal}:\n\n{code}")
                .with_category("code")
                .with_description("Refactor code with specific goals")
                .builtin(),
        ];
        
        for tmpl in templates {
            self.templates.insert(tmpl.id.clone(), tmpl);
        }
    }

    pub fn add_template(&mut self, template: PromptTemplate) {
        self.templates.insert(template.id.clone(), template);
    }

    pub fn remove_template(&mut self, id: &str) -> Option<PromptTemplate> {
        let removed = self.templates.remove(id);
        if removed.is_some() {
            self.favorites.retain(|fid| fid != id);
            self.recent.retain(|rid| rid != id);
        }
        removed
    }

    pub fn get_template(&self, id: &str) -> Option<&PromptTemplate> {
        self.templates.get(id)
    }

    pub fn get_template_mut(&mut self, id: &str) -> Option<&mut PromptTemplate> {
        self.templates.get_mut(id)
    }

    pub fn use_template(&mut self, id: &str) -> Option<&PromptTemplate> {
        if let Some(template) = self.templates.get_mut(id) {
            template.increment_usage();
            self.recent.retain(|rid| rid != id);
            self.recent.insert(0, id.to_string());
            if self.recent.len() > 10 {
                self.recent.truncate(10);
            }
            return self.templates.get(id);
        }
        None
    }

    pub fn toggle_favorite(&mut self, id: &str) -> bool {
        if let Some(template) = self.templates.get_mut(id) {
            template.toggle_favorite();
            if template.is_favorite {
                if !self.favorites.contains(&id.to_string()) {
                    self.favorites.push(id.to_string());
                }
            } else {
                self.favorites.retain(|fid| fid != id);
            }
            true
        } else {
            false
        }
    }

    pub fn add_category(&mut self, category: PromptCategory) {
        self.categories.insert(category.id.clone(), category);
    }

    pub fn get_category(&self, id: &str) -> Option<&PromptCategory> {
        self.categories.get(id)
    }

    pub fn all_templates(&self) -> Vec<&PromptTemplate> {
        self.templates.values().collect()
    }

    pub fn templates_by_category(&self, category: &str) -> Vec<&PromptTemplate> {
        self.templates.values().filter(|t| t.category == category).collect()
    }

    pub fn favorite_templates(&self) -> Vec<&PromptTemplate> {
        self.favorites
            .iter()
            .filter_map(|id| self.templates.get(id))
            .collect()
    }

    pub fn recent_templates(&self) -> Vec<&PromptTemplate> {
        self.recent
            .iter()
            .filter_map(|id| self.templates.get(id))
            .collect()
    }

    pub fn search(&self, query: &str) -> Vec<&PromptTemplate> {
        self.templates
            .values()
            .filter(|t| t.matches_query(query))
            .collect()
    }

    pub fn filtered_templates(&self) -> Vec<&PromptTemplate> {
        let mut results: Vec<&PromptTemplate> = if let Some(ref cat) = self.category_filter {
            self.templates_by_category(cat)
        } else {
            self.all_templates()
        };

        if let Some(ref filter) = self.filter {
            results.retain(|t| t.matches_query(filter));
        }

        results.sort_by(|a, b| b.usage_count.cmp(&a.usage_count));
        results
    }

    pub fn set_filter(&mut self, filter: Option<String>) {
        self.filter = filter;
    }

    pub fn set_category_filter(&mut self, category: Option<String>) {
        self.category_filter = category;
    }

    pub fn template_count(&self) -> usize {
        self.templates.len()
    }

    pub fn category_count(&self) -> usize {
        self.categories.len()
    }

    pub fn all_categories(&self) -> Vec<&PromptCategory> {
        self.categories.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_category() {
        let cat = PromptCategory::new("code", "Code")
            .with_description("Coding prompts")
            .with_icon("code");

        assert_eq!(cat.id, "code");
        assert_eq!(cat.name, "Code");
        assert_eq!(cat.description, Some("Coding prompts".to_string()));
    }

    #[test]
    fn test_prompt_template_creation() {
        let tmpl = PromptTemplate::new()
            .with_name("Test")
            .with_template("Hello {name}!")
            .with_category("general");

        assert_eq!(tmpl.name, "Test");
        assert_eq!(tmpl.variables, vec!["name"]);
        assert!(tmpl.has_variables());
    }

    #[test]
    fn test_prompt_template_render() {
        let tmpl = PromptTemplate::new()
            .with_template("Hello {name}, you are {age} years old.");

        let mut values = HashMap::new();
        values.insert("name".to_string(), "Alice".to_string());
        values.insert("age".to_string(), "30".to_string());

        let result = tmpl.render(&values);
        assert_eq!(result, "Hello Alice, you are 30 years old.");
    }

    #[test]
    fn test_prompt_template_extract_variables() {
        let tmpl = PromptTemplate::new()
            .with_template("{a} and {b} and {a} again");
        
        assert_eq!(tmpl.variables, vec!["a", "b"]);
    }

    #[test]
    fn test_prompt_template_increment_usage() {
        let mut tmpl = PromptTemplate::new();
        assert_eq!(tmpl.usage_count, 0);
        
        tmpl.increment_usage();
        assert_eq!(tmpl.usage_count, 1);
    }

    #[test]
    fn test_prompt_template_favorite() {
        let mut tmpl = PromptTemplate::new();
        assert!(!tmpl.is_favorite);
        
        tmpl.toggle_favorite();
        assert!(tmpl.is_favorite);
        
        tmpl.toggle_favorite();
        assert!(!tmpl.is_favorite);
    }

    #[test]
    fn test_prompt_library_creation() {
        let lib = PromptLibrary::new();
        assert!(lib.template_count() > 0);
        assert!(lib.category_count() > 0);
    }

    #[test]
    fn test_prompt_library_add_template() {
        let mut lib = PromptLibrary::new();
        let initial_count = lib.template_count();
        
        lib.add_template(
            PromptTemplate::new()
                .with_name("Custom")
                .with_template("Custom template")
        );
        
        assert_eq!(lib.template_count(), initial_count + 1);
    }

    #[test]
    fn test_prompt_library_use_template() {
        let mut lib = PromptLibrary::new();
        let id = lib.templates.keys().next().unwrap().clone();
        
        let result = lib.use_template(&id);
        assert!(result.is_some());
        assert_eq!(result.unwrap().usage_count, 1);
        assert!(lib.recent.contains(&id));
    }

    #[test]
    fn test_prompt_library_toggle_favorite() {
        let mut lib = PromptLibrary::new();
        let id = lib.templates.keys().next().unwrap().clone();
        
        lib.toggle_favorite(&id);
        assert!(lib.favorites.contains(&id));
        assert!(lib.get_template(&id).unwrap().is_favorite);
        
        lib.toggle_favorite(&id);
        assert!(!lib.favorites.contains(&id));
    }

    #[test]
    fn test_prompt_library_search() {
        let lib = PromptLibrary::new();
        
        let results = lib.search("explain");
        assert!(!results.is_empty());
    }

    #[test]
    fn test_prompt_library_by_category() {
        let lib = PromptLibrary::new();
        
        let code_templates = lib.templates_by_category("code");
        assert!(!code_templates.is_empty());
    }

    #[test]
    fn test_prompt_library_filter() {
        let mut lib = PromptLibrary::new();
        lib.set_category_filter(Some("code".to_string()));
        
        let filtered = lib.filtered_templates();
        assert!(filtered.iter().all(|t| t.category == "code"));
    }

    #[test]
    fn test_prompt_library_remove_template() {
        let mut lib = PromptLibrary::new();
        let id = lib.templates.keys().next().unwrap().clone();
        let initial_count = lib.template_count();
        
        let removed = lib.remove_template(&id);
        assert!(removed.is_some());
        assert_eq!(lib.template_count(), initial_count - 1);
    }
}
