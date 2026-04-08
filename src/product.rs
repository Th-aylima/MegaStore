#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price: f64,
    pub stock: u32,
    pub tags: Vec<String>,
}

impl Product {
    pub fn new(
        id: u64,
        name: &str,
        brand: &str,
        category: &str,
        price: f64,
        stock: u32,
        tags: Vec<&str>,
    ) -> Self {
        Product {
            id,
            name: name.to_string(),
            brand: brand.to_string(),
            category: category.to_string(),
            price,
            stock,
            tags: tags.into_iter().map(|t| t.to_string()).collect(),
        }
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.to_lowercase();
        self.name.to_lowercase().contains(&q)
            || self.brand.to_lowercase().contains(&q)
            || self.category.to_lowercase().contains(&q)
            || self.tags.iter().any(|t| t.to_lowercase().contains(&q))
    }
}

impl std::fmt::Display for Product {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[ID: {}] {} | Marca: {} | Categoria: {} | Preço: R${:.2} | Estoque: {}",
            self.id, self.name, self.brand, self.category, self.price, self.stock
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_product_creation() {
        let product = Product::new(
            1,
            "Notebook Pro X",
            "TechBrand",
            "Eletrônicos",
            2999.99,
            10,
            vec!["notebook", "computador", "portátil"],
        );
        assert_eq!(product.id, 1);
        assert_eq!(product.name, "Notebook Pro X");
        assert_eq!(product.price, 2999.99);
    }

    #[test]
    fn test_matches_query_by_name() {
        let product = Product::new(2, "Teclado Mecânico RGB", "KeyMaster", "Periféricos", 350.0, 50, vec![]);
        assert!(product.matches_query("teclado"));
        assert!(product.matches_query("TECLADO"));
    }

    #[test]
    fn test_matches_query_by_brand() {
        let product = Product::new(3, "Mouse Gamer", "LogiTech", "Periféricos", 200.0, 30, vec![]);
        assert!(product.matches_query("logitech"));
    }

    #[test]
    fn test_matches_query_by_tag() {
        let product = Product::new(4, "Headset 7.1", "SoundMax", "Áudio", 450.0, 20, vec!["gamer", "som surround"]);
        assert!(product.matches_query("gamer"));
    }

    #[test]
    fn test_does_not_match_irrelevant_query() {
        let product = Product::new(5, "Cadeira Ergonômica", "ComfortChair", "Móveis", 1200.0, 5, vec![]);
        assert!(!product.matches_query("notebook"));
    }

    #[test]
    fn test_product_display() {
        let product = Product::new(6, "Monitor 4K", "ViewStar", "Monitores", 1800.0, 15, vec![]);
        let display = format!("{}", product);
        assert!(display.contains("Monitor 4K"));
        assert!(display.contains("ViewStar"));
    }
}
