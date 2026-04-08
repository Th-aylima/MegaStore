use std::collections::{HashMap, HashSet, VecDeque};

pub struct RecommendationGraph {
    adjacency_list: HashMap<u64, Vec<u64>>,
    co_occurrence: HashMap<(u64, u64), u32>,
}

impl RecommendationGraph {
    pub fn new() -> Self {
        RecommendationGraph {
            adjacency_list: HashMap::new(),
            co_occurrence: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, product_id: u64) {
        self.adjacency_list.entry(product_id).or_insert_with(Vec::new);
    }

    pub fn add_edge(&mut self, from: u64, to: u64) {
        self.adjacency_list.entry(to).or_insert_with(Vec::new);

        let neighbors = self.adjacency_list.entry(from).or_insert_with(Vec::new);
        if !neighbors.contains(&to) {
            neighbors.push(to);
        }

        let count = self.co_occurrence.entry((from, to)).or_insert(0);
        *count += 1;
    }

    pub fn add_undirected_edge(&mut self, a: u64, b: u64) {
        self.add_edge(a, b);
        self.add_edge(b, a);
    }

    pub fn record_purchase_session(&mut self, product_ids: &[u64]) {
        for i in 0..product_ids.len() {
            for j in 0..product_ids.len() {
                if i != j {
                    self.add_edge(product_ids[i], product_ids[j]);
                }
            }
        }
    }

    pub fn get_neighbors(&self, product_id: u64) -> Vec<u64> {
        match self.adjacency_list.get(&product_id) {
            Some(neighbors) => {
                let mut sorted = neighbors.clone();
                sorted.sort_by(|a, b| {
                    let count_a = self.co_occurrence.get(&(product_id, *a)).copied().unwrap_or(0);
                    let count_b = self.co_occurrence.get(&(product_id, *b)).copied().unwrap_or(0);
                    count_b.cmp(&count_a)
                });
                sorted
            }
            None => Vec::new(),
        }
    }

    pub fn recommend_bfs(&self, start_id: u64, max_depth: usize, limit: usize) -> Vec<u64> {
        let mut visited: HashSet<u64> = HashSet::new();
        let mut queue: VecDeque<(u64, usize)> = VecDeque::new();
        let mut recommendations: Vec<u64> = Vec::new();

        visited.insert(start_id);
        queue.push_back((start_id, 0));

        while let Some((current, depth)) = queue.pop_front() {
            if depth >= max_depth {
                continue;
            }

            let neighbors = self.get_neighbors(current);
            for neighbor in neighbors {
                if !visited.contains(&neighbor) {
                    visited.insert(neighbor);
                    recommendations.push(neighbor);
                    queue.push_back((neighbor, depth + 1));

                    if recommendations.len() >= limit {
                        return recommendations;
                    }
                }
            }
        }

        recommendations
    }

    pub fn out_degree(&self, product_id: u64) -> usize {
        self.adjacency_list
            .get(&product_id)
            .map(|v| v.len())
            .unwrap_or(0)
    }

    pub fn has_edge(&self, from: u64, to: u64) -> bool {
        self.adjacency_list
            .get(&from)
            .map(|neighbors| neighbors.contains(&to))
            .unwrap_or(false)
    }

    pub fn node_count(&self) -> usize {
        self.adjacency_list.len()
    }

    pub fn edge_count(&self) -> usize {
        self.adjacency_list.values().map(|v| v.len()).sum()
    }
    pub fn co_occurrence_count(&self, from: u64, to: u64) -> u32 {
        self.co_occurrence.get(&(from, to)).copied().unwrap_or(0)
    }
}

impl Default for RecommendationGraph {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_graph() -> RecommendationGraph {
        let mut graph = RecommendationGraph::new();

        graph.record_purchase_session(&[1, 2, 3]);
        graph.record_purchase_session(&[1, 4]);
        graph.record_purchase_session(&[2, 3]);
        graph.record_purchase_session(&[4, 5]);

        graph
    }

    #[test]
    fn test_add_edge_creates_connection() {
        let mut graph = RecommendationGraph::new();
        graph.add_edge(1, 2);
        assert!(graph.has_edge(1, 2));
        assert!(!graph.has_edge(2, 1));
    }

    #[test]
    fn test_undirected_edge_is_bidirectional() {
        let mut graph = RecommendationGraph::new();
        graph.add_undirected_edge(10, 20);
        assert!(graph.has_edge(10, 20));
        assert!(graph.has_edge(20, 10));
    }

    #[test]
    fn test_no_duplicate_edges() {
        let mut graph = RecommendationGraph::new();
        graph.add_edge(1, 2);
        graph.add_edge(1, 2);
        assert_eq!(graph.out_degree(1), 1);
    }

    #[test]
    fn test_co_occurrence_count_increments() {
        let mut graph = RecommendationGraph::new();
        graph.add_edge(1, 2);
        graph.add_edge(1, 2);
        assert!(graph.co_occurrence_count(1, 2) >= 1);
    }

    #[test]
    fn test_recommend_bfs_returns_related_products() {
        let graph = build_graph();
        let recs = graph.recommend_bfs(1, 2, 10);
        assert!(recs.contains(&2));
        assert!(recs.contains(&3));
        assert!(recs.contains(&4));
    }

    #[test]
    fn test_bfs_depth_limit() {
        let graph = build_graph();
        let recs_shallow = graph.recommend_bfs(1, 1, 10);
        assert!(!recs_shallow.contains(&5));

        let recs_deep = graph.recommend_bfs(1, 2, 10);
        assert!(recs_deep.contains(&5));
    }

    #[test]
    fn test_bfs_limit_respected() {
        let graph = build_graph();
        let recs = graph.recommend_bfs(1, 3, 2);
        assert!(recs.len() <= 2);
    }

    #[test]
    fn test_node_and_edge_count() {
        let graph = build_graph();
        assert!(graph.node_count() >= 5);
        assert!(graph.edge_count() > 0);
    }

    #[test]
    fn test_get_neighbors_for_unknown_node() {
        let graph = build_graph();
        let neighbors = graph.get_neighbors(9999);
        assert!(neighbors.is_empty());
    }
}
