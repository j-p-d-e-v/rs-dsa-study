#[cfg(test)]
pub mod test_dfs {
    use crate::{Edge, Graph, Node};
    use std::collections::{HashMap, HashSet};

    #[test]
    fn challenge_1() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'A', to: 'C' },
                Edge { from: 'B', to: 'D' },
                Edge { from: 'C', to: 'E' },
                Edge { from: 'E', to: 'C' },
            ],
        };
        #[derive(Debug, Clone)]
        pub struct NodeTracking {
            pub node: char,
        }
        let mut tracker: Vec<NodeTracking> = vec![NodeTracking { node: 'A' }];
        fn visit_node(current_node: &char, tracker: &mut Vec<NodeTracking>, graph: &Graph) {
            for edge in &graph.edges {
                let to = edge.to;
                if current_node == &edge.from {
                    if tracker.iter().find(|e| e.node == to).is_none() {
                        tracker.push(NodeTracking {
                            node: edge.to.to_owned(),
                        });
                        visit_node(&to, tracker, graph);
                    }
                }
            }
        }
        visit_node(&char::from('A'), &mut tracker, &graph);
        println!("Tracker: {:#?}", tracker);
    }

    #[test]
    fn challenge_2() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'A', to: 'C' },
                Edge { from: 'B', to: 'D' },
                Edge { from: 'D', to: 'A' },
                Edge { from: 'C', to: 'E' },
            ],
        };

        fn get_nodes_adjency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.clone());
                } else if node == &edge.to {
                    data.push(edge.from.clone());
                }
            }
            data.sort();
            data
        }
        let edges = graph.edges;
        let nodes_adjency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.to_owned(), get_nodes_adjency_list(&node, &edges))
            })
            .collect();
        fn is_target_node_reachable(
            adjency_list: &HashMap<char, Vec<char>>,
            current_node: &char,
            find_node: &char,
            visited_nodes: &mut HashMap<char, Node>,
            is_reachable: &mut bool,
        ) {
            if !*is_reachable {
                if find_node == current_node {
                    *is_reachable = true;
                } else if !visited_nodes.contains_key(current_node) {
                    visited_nodes.insert(
                        current_node.to_owned(),
                        Node {
                            id: current_node.to_owned(),
                        },
                    );
                    if let Some(neighbors) = adjency_list.get(current_node) {
                        for n in neighbors {
                            is_target_node_reachable(
                                adjency_list,
                                n,
                                find_node,
                                visited_nodes,
                                is_reachable,
                            );
                            if *is_reachable {
                                break;
                            }
                        }
                    }
                }
            }
        }
        for (starting_node, find_node, expected) in [
            ('A', 'E', true),
            ('E', 'A', true),
            ('C', 'D', true),
            ('C', 'A', true),
            ('A', 'F', false),
            ('D', 'E', true),
        ] {
            println!("{} == {}", starting_node, find_node);
            let mut visited_nodes: HashMap<char, Node> = HashMap::new();
            let mut is_reachable = false;
            is_target_node_reachable(
                &nodes_adjency_list,
                &starting_node,
                &find_node,
                &mut visited_nodes,
                &mut is_reachable,
            );
            assert_eq!(is_reachable, expected);
        }
    }

    #[test]
    fn challenge_3() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
                Node { id: 'F' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'C' },
                Edge { from: 'D', to: 'E' },
                // F is isolated
            ],
        };

        fn get_adjency_lists(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                } else if node == &edge.to {
                    data.push(edge.from.to_owned());
                }
            }
            data.sort();
            data
        }

        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.to_owned(), get_adjency_lists(&node, &graph.edges))
            })
            .collect();

        println!("{:#?}", nodes_adjacency_list);

        fn group_nodes(
            adjaceny_list: &HashMap<char, Vec<char>>,
            visited_nodes: &mut HashMap<char, usize>,
            index: &usize,
            current_node: &char,
        ) {
            if !visited_nodes.contains_key(current_node) {
                visited_nodes.insert(current_node.to_owned(), index.to_owned());
                if let Some(neighbors) = adjaceny_list.get(current_node) {
                    for next_node in neighbors {
                        group_nodes(adjaceny_list, visited_nodes, index, next_node);
                    }
                }
            }
        }
        let mut visited_nodes: HashMap<char, usize> = HashMap::new();
        let mut components: HashMap<usize, Vec<char>> = HashMap::new();
        let mut index: usize = 1;
        for node in &graph.nodes {
            if visited_nodes.contains_key(&node.id) {
                continue;
            }
            group_nodes(&nodes_adjacency_list, &mut visited_nodes, &index, &node.id);
            index += 1;
        }

        for (node, index) in &visited_nodes {
            components
                .entry(index.to_owned())
                .and_modify(|item| {
                    item.push(node.to_owned());
                })
                .or_insert(vec![node.to_owned()]);
        }
        for item in &mut components {
            item.1.sort();
        }
        println!("Visited Nodes: {:#?}", visited_nodes);
        println!("Components: {:#?}", components);
        for (index, expected) in vec![
            (1, vec!['A', 'B', 'C']),
            (2, vec!['D', 'E']),
            (3, vec!['F']),
        ] {
            println!("{}", "=".repeat(10));
            println!("Test Case: {:?}", expected);
            if let Some(component) = components.get(&index) {
                assert_eq!(component.to_owned(), expected);
            } else {
                assert!(false, "unable to find component");
            }
        }
    }

    #[test]
    fn challenge_4a() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
                Node { id: 'F' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'C' },
                Edge { from: 'C', to: 'D' },
                Edge { from: 'E', to: 'F' }, // separate component, still no cycle
            ],
        };

        fn get_nodes_adjacency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                } else if node == &edge.to {
                    data.push(edge.from.to_owned());
                }
            }
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.clone(), get_nodes_adjacency_list(&node, &graph.edges))
            })
            .collect();
        let mut visited_nodes: HashSet<char> = HashSet::new();
        let mut is_cyclic: bool = false;
        fn has_cycle(
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            visited_nodes: &mut HashSet<char>,
            current_node: &char,
            parent_node: &char,
            is_cyclic: &mut bool,
        ) {
            if !visited_nodes.contains(current_node) && !*is_cyclic {
                visited_nodes.insert(current_node.to_owned());
                if let Some(neighbors) = nodes_adjacency_list.get(current_node) {
                    for next_node in neighbors {
                        if next_node == current_node {
                            continue;
                        }
                        if !visited_nodes.contains(next_node) {
                            has_cycle(
                                nodes_adjacency_list,
                                visited_nodes,
                                next_node,
                                current_node,
                                is_cyclic,
                            );
                        } else if parent_node != next_node {
                            println!(
                                "Parent: {}, Next Node: {}, Current Node: {}",
                                parent_node, next_node, current_node
                            );
                            *is_cyclic = true;
                            break;
                        }
                    }
                }
            }
        }
        println!("{:#?}", nodes_adjacency_list);
        for node in &graph.nodes {
            if !visited_nodes.contains(&node.id) {
                has_cycle(
                    &nodes_adjacency_list,
                    &mut visited_nodes,
                    &node.id,
                    &node.id,
                    &mut is_cyclic,
                );
                if is_cyclic {
                    break;
                }
            }
        }
        assert_eq!(false, is_cyclic, "The dataset is not cyclic");
    }

    #[test]
    fn challenge_4b() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'C' },
                Edge { from: 'C', to: 'A' }, // cycle here: A-B-C-A
                Edge { from: 'C', to: 'D' }, // tail from the cycle
            ],
        };
        fn get_nodes_adjacency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                } else if node == &edge.to {
                    data.push(edge.from.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.clone(), get_nodes_adjacency_list(&node, &graph.edges))
            })
            .collect();
        let mut visited_nodes: HashSet<char> = HashSet::new();
        let mut is_cyclic: bool = false;
        fn has_cycle(
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            visited_nodes: &mut HashSet<char>,
            current_node: &char,
            parent_node: &char,
            is_cyclic: &mut bool,
        ) {
            if !visited_nodes.contains(current_node) {
                visited_nodes.insert(current_node.to_owned());
                if let Some(neighbors) = nodes_adjacency_list.get(current_node) {
                    for next_node in neighbors {
                        if next_node == current_node {
                            continue;
                        }
                        if *is_cyclic {
                            break;
                        }
                        if !visited_nodes.contains(next_node) {
                            has_cycle(
                                nodes_adjacency_list,
                                visited_nodes,
                                next_node,
                                current_node,
                                is_cyclic,
                            );
                        } else if parent_node != next_node {
                            println!(
                                "Parent: {}, Next Node: {}, Current Node: {}",
                                parent_node, next_node, current_node
                            );
                            *is_cyclic = true;
                            break;
                        }
                    }
                }
            }
        }
        println!("{:#?}", nodes_adjacency_list);
        for node in &graph.nodes {
            if !visited_nodes.contains(&node.id) {
                has_cycle(
                    &nodes_adjacency_list,
                    &mut visited_nodes,
                    &node.id,
                    &node.id,
                    &mut is_cyclic,
                );
                if is_cyclic {
                    break;
                }
            }
        }
        assert_eq!(true, is_cyclic, "The dataset is cyclic");
    }

    #[test]
    fn challenge_4c() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
                Node { id: 'F' },
            ],
            edges: vec![
                // component 1 (no cycle)
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'C' },
                // component 2 (has a cycle)
                Edge { from: 'D', to: 'E' },
                Edge { from: 'E', to: 'F' },
                Edge { from: 'F', to: 'D' },
            ],
        };
        fn get_nodes_adjacency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                } else if node == &edge.to {
                    data.push(edge.from.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.clone(), get_nodes_adjacency_list(&node, &graph.edges))
            })
            .collect();
        let mut visited_nodes: HashSet<char> = HashSet::new();
        let mut is_cyclic: bool = false;
        fn has_cycle(
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            visited_nodes: &mut HashSet<char>,
            current_node: &char,
            parent_node: &char,
            is_cyclic: &mut bool,
        ) {
            if !visited_nodes.contains(current_node) {
                visited_nodes.insert(current_node.to_owned());
                if let Some(neighbors) = nodes_adjacency_list.get(current_node) {
                    for next_node in neighbors {
                        if next_node == current_node {
                            continue;
                        }
                        if *is_cyclic {
                            break;
                        }
                        if !visited_nodes.contains(next_node) {
                            has_cycle(
                                nodes_adjacency_list,
                                visited_nodes,
                                next_node,
                                current_node,
                                is_cyclic,
                            );
                        } else if parent_node != next_node {
                            println!(
                                "Parent: {}, Next Node: {}, Current Node: {}",
                                parent_node, next_node, current_node
                            );
                            *is_cyclic = true;
                            break;
                        }
                    }
                }
            }
        }
        println!("{:#?}", nodes_adjacency_list);
        for node in &graph.nodes {
            if !visited_nodes.contains(&node.id) {
                has_cycle(
                    &nodes_adjacency_list,
                    &mut visited_nodes,
                    &node.id,
                    &node.id,
                    &mut is_cyclic,
                );
                if is_cyclic {
                    break;
                }
            }
        }
        assert_eq!(true, is_cyclic, "The dataset is cyclic");
    }

    #[test]
    fn challenge_5() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
                Node { id: 'F' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'A', to: 'C' },
                Edge { from: 'B', to: 'D' },
                Edge { from: 'B', to: 'E' },
                Edge { from: 'C', to: 'F' },
            ],
        };

        fn get_node_adjacency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                } else if node == &edge.to {
                    data.push(edge.from.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node, get_node_adjacency_list(&node, &graph.edges))
            })
            .collect();
        println!("Nodes Adjacency List: {:#?}", nodes_adjacency_list);
        fn find_node(
            starting_node: &char,
            find_node: &char,
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            visited_nodes: &mut HashSet<char>,
        ) -> bool {
            let mut nodes: Vec<char> = vec![starting_node.to_owned()];
            while let Some(node) = nodes.pop() {
                let current_node = node.to_owned();
                if !visited_nodes.contains(&current_node) {
                    println!("Current Node: {}", current_node);
                    visited_nodes.insert(current_node.to_owned());
                    if &current_node == find_node {
                        return true;
                    }
                    if let Some(neighbors) = nodes_adjacency_list.get(&current_node) {
                        for neighbor in neighbors {
                            nodes.push(neighbor.to_owned());
                        }
                    }
                    println!("Nodes: {:?}", nodes);
                }
            }
            false
        }
        for (starting_node, target_node, expected) in vec![
            ('A', 'E', true),
            ('B', 'C', true),
            ('A', 'Z', false),
            ('F', 'D', true),
        ] {
            println!(
                "{}{} - {}{}",
                "=".repeat(5),
                starting_node,
                target_node,
                "=".repeat(5)
            );
            let mut visited_nodes: HashSet<char> = HashSet::new();
            let is_found = find_node(
                &starting_node,
                &target_node,
                &nodes_adjacency_list,
                &mut visited_nodes,
            );
            assert_eq!(is_found, expected);
            println!("Is Found: {}", is_found);
        }
    }

    #[test]
    fn challenge_6() {
        // let graph = Graph {
        //     nodes: vec![
        //         Node { id: 'A' },
        //         Node { id: 'B' },
        //         Node { id: 'C' },
        //         Node { id: 'D' },
        //         Node { id: 'E' },
        //         Node { id: 'F' },
        //         Node { id: 'G' },
        //         Node { id: 'H' },
        //     ],
        //     edges: vec![
        //         Edge { from: 'A', to: 'B' },
        //         Edge { from: 'A', to: 'C' },
        //         Edge { from: 'B', to: 'D' },
        //         Edge { from: 'B', to: 'E' },
        //         Edge { from: 'C', to: 'F' },
        //         Edge { from: 'F', to: 'G' },
        //         Edge { from: 'E', to: 'H' },
        //         // note: G is reachable via A->C->F->G
        //     ],
        // };

        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'A', to: 'C' },
                Edge { from: 'B', to: 'D' },
                Edge { from: 'C', to: 'D' },
                Edge { from: 'D', to: 'E' },
            ],
        };

        fn get_node_adjacency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                } else if node == &edge.to {
                    data.push(edge.from.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node, get_node_adjacency_list(&node, &graph.edges))
            })
            .collect();
        println!("Nodes Adjacency List: {:#?}", nodes_adjacency_list);
        fn find_node(
            starting_node: &char,
            find_node: &char,
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
        ) -> Vec<char> {
            let mut nodes: Vec<char> = vec![starting_node.to_owned()];
            let mut is_found: bool = false;
            let mut parent_node_tracking: HashMap<char, char> =
                HashMap::from([(starting_node.to_owned(), starting_node.to_owned())]);
            while let Some(node) = nodes.pop() {
                let current_node = node.to_owned();
                println!("Current Node: {}", current_node);
                if &current_node == find_node {
                    is_found = true;
                    break;
                }
                if let Some(neighbors) = nodes_adjacency_list.get(&current_node) {
                    for neighbor in neighbors {
                        if !parent_node_tracking.contains_key(neighbor) {
                            nodes.push(neighbor.to_owned());
                            parent_node_tracking
                                .entry(neighbor.to_owned())
                                .or_insert(current_node.to_owned());
                        }
                    }
                }
                println!("Nodes: {:?}", nodes);
            }
            println!("Parent Node Tracking: {:#?}", parent_node_tracking);
            if is_found {
                let mut paths: Vec<char> = vec![find_node.to_owned()];
                let mut current_node: char = find_node.to_owned();
                loop {
                    if let Some(parent_node) = parent_node_tracking.get(&current_node)
                        && &current_node != parent_node
                    {
                        paths.push(parent_node.to_owned());
                        current_node = parent_node.to_owned();
                    } else {
                        break;
                    }
                }
                paths.reverse();
                paths
            } else {
                vec![]
            }
        }
        for (starting_node, target_node, expected) in vec![
            // ('B', 'G', vec!['B', 'A', 'C', 'F', 'G']),
            // ('E', 'F', vec!['E', 'B', 'A', 'C', 'F']),
            // ('F', 'D', vec!['F', 'C', 'A', 'B', 'D']),
            // ('A', 'G', vec!['A', 'C', 'F', 'G']),
            // ('A', 'Z', vec![]),
            // ('A', 'H', vec!['A', 'B', 'E', 'H']),
            ('A', 'E', vec!['A', 'C', 'D', 'E']),
            ('B', 'E', vec!['B', 'D', 'E']),
            ('C', 'E', vec!['C', 'D', 'E']),
        ] {
            println!(
                "{}{} - {}{}",
                "=".repeat(5),
                starting_node,
                target_node,
                "=".repeat(5)
            );
            let paths = find_node(&starting_node, &target_node, &nodes_adjacency_list);
            println!("Paths {:?}", paths);
            assert_eq!(paths, expected);
        }
    }

    #[test]
    fn challenge_7() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
                Node { id: 'F' },
                Node { id: 'G' },
            ],
            edges: vec![
                // component 1 (has a cycle): A - B - C - A
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'C' },
                Edge { from: 'C', to: 'A' },
                // extra tail from the cycle
                Edge { from: 'C', to: 'D' },
                // component 2 (no cycle): E - F - G
                Edge { from: 'E', to: 'F' },
                Edge { from: 'F', to: 'G' },
            ],
        };

        fn get_nodes_adjacency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.to {
                    data.push(edge.from.to_owned());
                } else if node == &edge.from {
                    data.push(edge.to.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (
                    node.to_owned(),
                    get_nodes_adjacency_list(&node, &graph.edges),
                )
            })
            .collect();
        println!("Nodes Adjacency List: {:#?}", nodes_adjacency_list);

        fn has_cycle(starting_node: &char, adjacency_list: &HashMap<char, Vec<char>>) -> bool {
            let mut parent_tracker: HashMap<char, char> =
                HashMap::from([(starting_node.to_owned(), starting_node.to_owned())]);
            let mut nodes_stack: Vec<char> = vec![starting_node.to_owned()];
            let mut cycle_paths: Vec<char> = Vec::from(vec![starting_node.to_owned()]);
            let mut visited_nodes: HashSet<char> = HashSet::new();
            let mut is_found = false;
            while let Some(current_node) = nodes_stack.pop() {
                if !visited_nodes.contains(&current_node) {
                    visited_nodes.insert(current_node.to_owned());
                    let current_parent_node: char =
                        if let Some(parent) = parent_tracker.get(&current_node) {
                            parent.to_owned()
                        } else {
                            starting_node.to_owned()
                        };
                    if let Some(neigbors) = adjacency_list.get(&current_node) {
                        println!("Current Node: {}, Neighbors: {:?}", current_node, neigbors);
                        for neighbor in neigbors {
                            if parent_tracker.contains_key(neighbor)
                                && !visited_nodes.contains(neighbor)
                            {
                                parent_tracker.insert(neighbor.to_owned(), current_node);
                            }
                            if parent_tracker.contains_key(neighbor) {
                                if neighbor != &current_parent_node {
                                    println!("Cycle: {}", neighbor);
                                    is_found = true;
                                    break;
                                }
                            }
                            nodes_stack.push(neighbor.to_owned());
                            parent_tracker.insert(neighbor.to_owned(), current_node);
                        }
                    }
                }
                if is_found {
                    break;
                }
            }
            println!("Parent Tracker: {:#?}", parent_tracker);
            println!("Cycle Paths: {:#?}", cycle_paths);

            println!("Visited Nodes: {:?}", visited_nodes);
            false
        }

        for node in &graph.nodes {
            let starting_node = &node.id;
            let is_cyclic = has_cycle(&starting_node, &nodes_adjacency_list);
            println!("{}> {} / {:?}", "=".repeat(5), starting_node, is_cyclic);
            break;
        }
    }

    #[test]
    fn challenge_8a() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'C' },
                Edge { from: 'C', to: 'A' }, // cycle
                Edge { from: 'C', to: 'D' },
                Edge { from: 'D', to: 'E' },
            ],
        };

        fn get_nodes_adjancency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.clone(), get_nodes_adjancency_list(&node, &graph.edges))
            })
            .collect();
        println!("Nodes Adjacency List : {:#?}", nodes_adjacency_list);

        fn has_cycle(
            current_node: &char,
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            is_cyclic: &mut bool,
            cycle_paths: &mut Vec<char>,
        ) -> bool {
            println!("Current Node: {}", current_node);
            if cycle_paths.contains(current_node) {
                *is_cyclic = true;
            } else {
                cycle_paths.push(current_node.to_owned());
                if let Some(neighbors) = nodes_adjacency_list.get(current_node)
                    && !neighbors.is_empty()
                {
                    for neighbor in neighbors {
                        if has_cycle(neighbor, nodes_adjacency_list, is_cyclic, cycle_paths) {
                            break;
                        }
                    }
                }
                cycle_paths.pop();
            }
            *is_cyclic
        }

        for (starting_node, expected) in [('A', true), ('B', true), ('D', false), ('E', false)] {
            println!("{} {} {}", "=".repeat(5), starting_node, "=".repeat(5));

            let mut is_cyclic = false;
            let mut cycle_paths: Vec<char> = Vec::new();
            has_cycle(
                &starting_node,
                &nodes_adjacency_list,
                &mut is_cyclic,
                &mut cycle_paths,
            );
            println!("Cycle Paths: {:?}", cycle_paths);
            println!("Is Cyclic: {:?}", is_cyclic);
            assert_eq!(expected, is_cyclic);
        }
    }

    #[test]
    fn challenge_8b() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
                Node { id: 'F' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'A', to: 'C' },
                Edge { from: 'B', to: 'D' },
                Edge { from: 'C', to: 'D' },
                Edge { from: 'D', to: 'F' }, // D is NOT a leaf
                Edge { from: 'D', to: 'E' },
                Edge { from: 'F', to: 'B' },
            ],
        };
        fn get_nodes_adjancency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.clone(), get_nodes_adjancency_list(&node, &graph.edges))
            })
            .collect();
        println!("Nodes Adjacency List : {:#?}", nodes_adjacency_list);

        fn has_cycle(
            current_node: &char,
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            is_cyclic: &mut bool,
            in_stack: &mut Vec<char>,
            done: &mut HashSet<char>,
        ) -> bool {
            println!("Current Node: {}", current_node);
            if done.contains(current_node) {
                *is_cyclic = true
            } else if in_stack.contains(current_node) {
                *is_cyclic = true;
            } else {
                in_stack.push(current_node.to_owned());
                if let Some(neighbors) = nodes_adjacency_list.get(current_node)
                    && !neighbors.is_empty()
                {
                    for neighbor in neighbors {
                        if !done.contains(neighbor) {
                            if has_cycle(neighbor, nodes_adjacency_list, is_cyclic, in_stack, done)
                            {
                                break;
                            }
                        }
                    }
                }
                done.insert(current_node.to_owned());
                in_stack.pop();
            }
            *is_cyclic
        }

        for (starting_node, expected) in [('A', true), ('C', true), ('B', true), ('E', false)] {
            println!("{} {} {}", "=".repeat(5), starting_node, "=".repeat(5));
            let mut is_cyclic = false;
            let mut in_stack: Vec<char> = Vec::new();
            let mut done: HashSet<char> = HashSet::new();
            has_cycle(
                &starting_node,
                &nodes_adjacency_list,
                &mut is_cyclic,
                &mut in_stack,
                &mut done,
            );
            println!("In Stack: {:?}", in_stack);
            println!("Is Cyclic: {:?}", is_cyclic);
            assert_eq!(expected, is_cyclic);
        }
    }

    #[test]
    fn challenge_8c() {
        let graph = Graph {
            nodes: vec![Node { id: 'A' }, Node { id: 'B' }, Node { id: 'C' }],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'B' }, // self-loop cycle
                Edge { from: 'B', to: 'C' },
            ],
        };
        fn get_nodes_adjancency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.clone(), get_nodes_adjancency_list(&node, &graph.edges))
            })
            .collect();
        println!("Nodes Adjacency List : {:#?}", nodes_adjacency_list);

        fn has_cycle(
            current_node: &char,
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            is_cyclic: &mut bool,
            in_stack: &mut Vec<char>,
            done: &mut HashSet<char>,
        ) -> bool {
            println!("Current Node: {}", current_node);
            if done.contains(current_node) {
                *is_cyclic = true
            } else if in_stack.contains(current_node) {
                *is_cyclic = true;
            } else {
                in_stack.push(current_node.to_owned());
                if let Some(neighbors) = nodes_adjacency_list.get(current_node)
                    && !neighbors.is_empty()
                {
                    for neighbor in neighbors {
                        if !done.contains(neighbor) {
                            if has_cycle(neighbor, nodes_adjacency_list, is_cyclic, in_stack, done)
                            {
                                break;
                            }
                        }
                    }
                }
                done.insert(current_node.to_owned());
                in_stack.pop();
            }
            *is_cyclic
        }

        for (starting_node, expected) in [('A', true), ('C', false), ('B', true), ('E', false)] {
            println!("{} {} {}", "=".repeat(5), starting_node, "=".repeat(5));
            let mut is_cyclic = false;
            let mut in_stack: Vec<char> = Vec::new();
            let mut done: HashSet<char> = HashSet::new();
            has_cycle(
                &starting_node,
                &nodes_adjacency_list,
                &mut is_cyclic,
                &mut in_stack,
                &mut done,
            );
            println!("In Stack: {:?}", in_stack);
            println!("Is Cyclic: {:?}", is_cyclic);
            assert_eq!(expected, is_cyclic);
        }
    }

    #[test]
    fn challenge_8d() {
        let graph = Graph {
            nodes: vec![
                Node { id: 'A' },
                Node { id: 'B' },
                Node { id: 'C' },
                Node { id: 'D' },
                Node { id: 'E' },
                Node { id: 'F' },
            ],
            edges: vec![
                Edge { from: 'A', to: 'B' },
                Edge { from: 'B', to: 'C' },
                // separate component with cycle
                Edge { from: 'D', to: 'E' },
                Edge { from: 'E', to: 'F' },
                Edge { from: 'F', to: 'D' }, // cycle
            ],
        };
        fn get_nodes_adjancency_list(node: &char, edges: &Vec<Edge>) -> Vec<char> {
            let mut data: Vec<char> = Vec::new();
            for edge in edges {
                if node == &edge.from {
                    data.push(edge.to.to_owned());
                }
            }
            data.sort();
            data
        }
        let nodes_adjacency_list: HashMap<char, Vec<char>> = graph
            .nodes
            .iter()
            .map(|item| {
                let node = item.id;
                (node.clone(), get_nodes_adjancency_list(&node, &graph.edges))
            })
            .collect();
        println!("Nodes Adjacency List : {:#?}", nodes_adjacency_list);

        fn has_cycle(
            current_node: &char,
            nodes_adjacency_list: &HashMap<char, Vec<char>>,
            is_cyclic: &mut bool,
            in_stack: &mut Vec<char>,
            done: &mut HashSet<char>,
        ) -> bool {
            println!("Current Node: {}", current_node);
            if done.contains(current_node) {
                *is_cyclic = true
            } else if in_stack.contains(current_node) {
                *is_cyclic = true;
            } else {
                in_stack.push(current_node.to_owned());
                if let Some(neighbors) = nodes_adjacency_list.get(current_node)
                    && !neighbors.is_empty()
                {
                    for neighbor in neighbors {
                        if !done.contains(neighbor) {
                            if has_cycle(neighbor, nodes_adjacency_list, is_cyclic, in_stack, done)
                            {
                                break;
                            }
                        }
                    }
                }
                done.insert(current_node.to_owned());
                in_stack.pop();
            }
            *is_cyclic
        }

        for (starting_node, expected) in [
            ('A', false),
            ('C', false),
            ('B', false),
            ('E', true),
            ('D', true),
            ('F', true),
        ] {
            println!("{} {} {}", "=".repeat(5), starting_node, "=".repeat(5));
            let mut is_cyclic = false;
            let mut in_stack: Vec<char> = Vec::new();
            let mut done: HashSet<char> = HashSet::new();
            has_cycle(
                &starting_node,
                &nodes_adjacency_list,
                &mut is_cyclic,
                &mut in_stack,
                &mut done,
            );
            println!("In Stack: {:?}", in_stack);
            println!("Is Cyclic: {:?}", is_cyclic);
            assert_eq!(expected, is_cyclic);
        }
    }
}
