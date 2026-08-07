use std::{collections::HashSet, error::Error, fs};

#[derive(Debug, PartialEq, Eq)]
struct Graph {
    nodes: Vec<Vec2>,
    adj_matrix: Vec<Vec<Option<Direction>>>,
}

impl Graph {
    fn new(rows: i64, cols: i64) -> Graph {
        let nodes = (0..cols)
            .flat_map(|c| 
                (0..rows)
                    .zip(std::iter::repeat(c))
                    .map(|(r, c)| Vec2 { x: r, y: c })
                    .collect::<Vec<Vec2>>())
            .collect::<Vec<Vec2>>();
        let adj_matrix: Vec<Vec<Option<Direction>>> = vec![vec![None; nodes.len()]; nodes.len()];

        Graph {
            nodes,
            adj_matrix,
        }
    }

    fn add_edge(&mut self, a: i64, b: i64, direction: Direction) {
        let a = a as usize;
        let b = b as usize;
        self.adj_matrix[a][b] = Some(direction.clone());
        self.adj_matrix[b][a] = Some(direction.clone());
    }

    fn check_edge(&self, a: i64, b: i64) -> bool {
        let a = a as usize;
        let b = b as usize;
        self.adj_matrix[a][b].is_some() || self.adj_matrix[b][a].is_some()
    }

    fn get_connected_components(&self) -> Vec<HashSet<Vec2>> {
        let mut visited: HashSet<Vec2> = HashSet::new();
        let mut queue: Vec<Vec2> = self.nodes.clone();
        let mut components: Vec<HashSet<Vec2>> = vec![];
        while let Some(start) = queue.pop() {
            if visited.contains(&start) {
                continue;
            }
            let mut stack: Vec<Vec2> = vec![start];
            let mut component: HashSet<Vec2> = HashSet::new();
            while let Some(current) = stack.pop() {
                component.insert(current);
                visited.insert(current);
                for neighbour in self.get_neighbours(current) {
                    if !visited.contains(&neighbour) {
                        stack.push(neighbour);
                    }
                }
            }
            components.push(component);
        }

        components
    }

    fn get_neighbours(&self, node: Vec2) -> HashSet<i64> {
        self.adj_matrix[node]
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_some())
            .map(|(idx, _)| idx)
            .collect()
    }

    fn get_edge_count(&self, component: &HashSet<i64>) -> i64 {
        let mut edges = 0;

        for node in component {
            edges += self.get_neighbours(*node).len();
        }

        edges / 2
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Eq, PartialEq, Copy, Hash)]
struct Vec2 {
    x: i64,
    y: i64,
}

#[derive(Debug, Eq, PartialEq)]
struct Garden {
    input: Vec<Vec<char>>,
    size: Vec2,
    garden: Graph,
}

impl From<&str> for Garden {
    fn from(input: &str) -> Self {
        let rows = input.lines().count();
        let cols = (input.len() / rows) - 1;
        let garden = Graph::new(rows, cols);
        let input = input.lines()
            .map(|l| l.chars()
                      .collect())
            .collect();
        let mut garden = Self {
            input,
            size: Vec2 { x: cols, y: rows },
            garden,
        };

        garden.load_str();
        
        garden
    }
}

impl Garden {
    fn hash(&self, pos: Vec2) -> i64 {
        (pos.x * self.cols) + pos.y
    }

    fn load_str(&mut self) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                let pos = Vec2 { x: row, y: col };
                let id = self.hash(pos);
                for (neighbour, direction) in self.get_neighbours(pos) {
                    let row1 = neighbour.x;
                    let col1 = neighbour.y;
                    let id1 = self.hash(neighbour);
                    if self.input[row][col] == self.input[row1][col1] {
                        self.garden.add_edge(id, id1, direction);
                    }
                }
            }
        }
    }

    fn get_neighbours(&self, pos: Vec2) -> Vec<(Vec2, Direction)> {
        let mut neighbours = vec![];

        if pos.x > 1 {
            neighbours.push((Vec2 { x: pos.x - 1, y: pos.y }, Direction::Vertical));
        }
        if pos.y > 1 {
            neighbours.push((Vec2 { x: pos.x, y: pos.y - 1 }, Direction::Horizontal));
        }
        if pos.x < self.rows - 1 {
            neighbours.push((Vec2 { x: pos.x + 1, y: pos.y }, Direction::Vertical));
        }
        if pos.y < self.cols - 1 {
            neighbours.push((Vec2 { x: pos.x, y: pos.y + 1 }, Direction::Horizontal));
        }

        neighbours
    }

    fn get_node_by_offset(&self, current: i64, offset: (i64, i64)) -> i64 {
        current + (offset.0 * self.size.x) + offset.1
    }

    fn get_regions(&self) -> Vec<HashSet<Vec2>> {
        self.garden.get_connected_components()
    }

    fn get_perimeter(&self, component: &HashSet<i64>) -> i64 {
        (component.len() * 4) - (2 * self.garden.get_edge_count(component))
    }

    fn get_sides(&self, component: &HashSet<i64>) -> i64 {
        0
    }

    fn get_area(&self, component: &HashSet<i64>) -> i64 {
        component.len()
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let map = Garden::from(input.as_ref());

    let regions = map.get_regions();

    let mut part_one = 0;
    for region in &regions {
        let perimeter = map.get_perimeter(region);
        let area = map.get_area(region);
        part_one += area * perimeter;
    }
    println!("Part one: {part_one}");

    let mut part_two = 0;
    for region in &regions {
        let sides = map.get_sides(region);
        let area = map.get_area(region);
        part_two += area * sides;
    }
    println!("Part two: {part_two}");

    Ok(())
}
