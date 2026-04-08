use std::collections::HashMap;
use crate::product::Product;

pub struct SearchEngine {
    index_by_id: HashMap<u64, Product>,
    index_by_category: HashMap<String, Vec<u64>>,
    index_by_brand: HashMap<String, Vec<u64>>,
}

impl SearchEngine {
    pub fn new() -> Self {
        SearchEngine {
            index_by_id: HashMap::new(),
            index_by_category: HashMap::new(),
            index_by_brand: HashMap::new(),
        }
    }

    pub fn index_product(&mut self, product: Product) {
        let id = product.id;
        let category_key = product.category.to_lowercase();
        let brand_key = product.brand.to_lowercase();
        self.index_by_category
            .entry(category_key)
            .or_insert_with(Vec::new)
            .push(id);

        self.index_by_brand
            .entry(brand_key)
            .or_insert_with(Vec::new)
            .push(id);

        self.index_by_id.insert(id, product);
    }

    pub fn find_by_id(&self, id: u64) -> Option<&Product> {
        self.index_by_id.get(&id)
    }

    pub fn find_by_category(&self, category: &str) -> Vec<&Product> {
        let key = category.to_lowercase();
        match self.index_by_category.get(&key) {
            Some(ids) => ids
                .iter()
                .filter_map(|id| self.index_by_id.get(id))
                .collect(),
            None => Vec::new(),
        }
    }

    pub fn find_by_brand(&self, brand: &str) -> Vec<&Product> {
        let key = brand.to_lowercase();
        match self.index_by_brand.get(&key) {
            Some(ids) => ids
                .iter()
                .filter_map(|id| self.index_by_id.get(id))
                .collect(),
            None => Vec::new(),
        }
    }

    pub fn search(&self, query: &str) -> Vec<&Product> {
        self.index_by_id
            .values()
            .filter(|p| p.matches_query(query))
            .collect()
    }

    pub fn search_with_filters(
        &self,
        query: &str,
        category: Option<&str>,
        min_price: Option<f64>,
        max_price: Option<f64>,
    ) -> Vec<&Product> {
        self.index_by_id
            .values()
            .filter(|p| {
                let query_ok = query.is_empty() || p.matches_query(query);

                let category_ok = match category {
                    Some(cat) => p.category.to_lowercase() == cat.to_lowercase(),
                    None => true,
                };

                let min_ok = min_price.map_or(true, |min| p.price >= min);
                let max_ok = max_price.map_or(true, |max| p.price <= max);

                query_ok && category_ok && min_ok && max_ok
            })
            .collect()
    }

    pub fn total_products(&self) -> usize {
        self.index_by_id.len()
    }
    pub fn list_categories(&self) -> Vec<&String> {
        self.index_by_category.keys().collect()
    }

    pub fn list_brands(&self) -> Vec<&String> {
        self.index_by_brand.keys().collect()
    }
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::product::Product;

    fn build_engine() -> SearchEngine {
        let mut engine = SearchEngine::new();
        engine.index_product(Product::new(1, "Notebook Pro X", "TechBrand", "Eletrônicos", 3000.0, 10, vec!["portátil"]));
        engine.index_product(Product::new(2, "Mouse Gamer", "LogiTech", "Periféricos", 200.0, 30, vec!["gamer"]));
        engine.index_product(Product::new(3, "Teclado Mecânico", "LogiTech", "Periféricos", 350.0, 25, vec!["gamer", "mecânico"]));
        engine.index_product(Product::new(4, "Monitor 4K UHD", "ViewStar", "Monitores", 1800.0, 5, vec!["4K", "ultra-wide"]));
        engine.index_product(Product::new(5, "Cadeira Gamer Pro", "ComfortChair", "Móveis", 1200.0, 8, vec!["gamer", "ergonômica"]));
        engine
    }

    #[test]
    fn test_find_by_id_existing() {
        let engine = build_engine();
        let product = engine.find_by_id(1);
        assert!(product.is_some());
        assert_eq!(product.unwrap().name, "Notebook Pro X");
    }

    #[test]
    fn test_find_by_id_not_found() {
        let engine = build_engine();
        assert!(engine.find_by_id(999).is_none());
    }

    #[test]
    fn test_find_by_category() {
        let engine = build_engine();
        let perifericos = engine.find_by_category("Periféricos");
        assert_eq!(perifericos.len(), 2);
    }

    #[test]
    fn test_find_by_brand_case_insensitive() {
        let engine = build_engine();
        let logitech = engine.find_by_brand("LOGITECH");
        assert_eq!(logitech.len(), 2);
    }

    #[test]
    fn test_search_textual() {
        let engine = build_engine();
        let results = engine.search("gamer");
        assert!(results.len() >= 2);
        assert!(results.iter().any(|p| p.name.contains("Mouse")));
    }

    #[test]
    fn test_search_with_price_filter() {
        let engine = build_engine();
        let results = engine.search_with_filters("", None, Some(0.0), Some(500.0));
        for p in &results {
            assert!(p.price <= 500.0);
        }
        assert!(results.len() >= 2);
    }

    #[test]
    fn test_search_with_category_filter() {
        let engine = build_engine();
        let results = engine.search_with_filters("", Some("Periféricos"), None, None);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.category == "Periféricos"));
    }

    #[test]
    fn test_total_products() {
        let engine = build_engine();
        assert_eq!(engine.total_products(), 5);
    }

    #[test]
    fn test_index_1_million_products_performance() {
        use std::time::Instant;
        let mut engine = SearchEngine::new();
        let start = Instant::now();

        for i in 0..1_000_000u64 {
            engine.index_product(Product::new(
                i,
                &format!("Produto {}", i),
                "MarcaX",
                "Categoria Genérica",
                i as f64 * 0.99,
                10,
                vec![],
            ));
        }
        let elapsed_insert = start.elapsed();

        let start_search = Instant::now();
        let found = engine.find_by_id(500_000);
        let elapsed_search = start_search.elapsed();

        assert!(found.is_some());
        println!("Inserção de 1.000.000 produtos: {:?}", elapsed_insert);
        println!("Busca por ID em 1.000.000 produtos: {:?}", elapsed_search);

        assert!(elapsed_search.as_millis() < 5);
    }
}
