use std::{collections::{HashMap, HashSet}, hash::Hash};

use crate::input;

type Coord = (i32, i32);
type Grid<V> = HashMap<Coord, V>;

pub fn run(input: &str) {
    let mut input = crate::input::read_file_to_vec(input);

    let mut instr_manual: HashMap<String,Vec<String>> = HashMap::new();
    for con_map in input {
        let (id_left, ids_right) = con_map.split_once("-").unwrap();
        let ids_right = ids_right.split(",");
        for id_right in ids_right {
            instr_manual.entry(id_right.to_string())
                .or_default()
                .push(id_left.to_string());
            instr_manual.entry(id_left.to_string())
                .or_default()
                .push(id_right.to_string());
        }
    }

    let mut instr_grid = instr_manual.clone();
    while instr_grid.len() > 1 {
        let lights_border: HashMap<String,Vec<String>> = instr_grid.extract_if(|_k, v| v.len() < 4).collect();
        for (k, v) in lights_border {
            for id_inner in v {
                if let Some(id_outer) = instr_grid.get_mut(&id_inner) {
                    id_outer.retain(|x| x != &k);
                }
            }
        }
    }
    println!("Part 1: {}", instr_grid.into_keys().next().unwrap());
    
    let light_grid_corners: HashMap<String,Vec<String>> = instr_manual.clone().extract_if(|_k, v| v.len() == 2).collect();
    let mut instr_grid = instr_manual.clone();
    
    let mut light_grid: Grid<String> = HashMap::new();
    let mut cur_node = light_grid_corners.into_keys().next().unwrap();
    let mut cur_coord = (0,0);
    light_grid.insert(cur_coord, cur_node.to_string());
    let mut placed = HashSet::new();
    placed.insert(cur_node.to_string());
    cur_node = instr_grid.get(&cur_node).unwrap().iter().next().unwrap().to_string();
    cur_coord.0 += 1;
    loop {
        light_grid.insert(cur_coord, cur_node.to_string());
        placed.insert(cur_node.to_string());
        if instr_grid.get(&cur_node).unwrap().len() == 2 {
            break;
        }
        cur_coord.0 += 1;
        cur_node = instr_grid.get(&cur_node).unwrap()
        .iter().filter(|&x| instr_grid.get(x).unwrap().len() <= 3 && !placed.contains(x))
        .next().unwrap().to_string();
    }
    let size = light_grid.len() as i32;
    for y in 1..size {
        
        for x in 0..size {
            let check_coord = (x as i32, y-1);
            let check_node = light_grid.get(&check_coord).unwrap();
            let cur_node = instr_grid.get(check_node).unwrap()
                .iter().filter(|&x| !placed.contains(x))
                .next().unwrap();
            light_grid.insert((x, y), cur_node.to_string());
            placed.insert(cur_node.to_string());
        }
    }
        
    let light_grid_vars = all_orientations(&light_grid, size);
    let coord_lights = [(47,30), (29,59), (56,35)];
    for grid in light_grid_vars {
        let switched_grid: HashMap<String, (i32,i32)> = grid.into_iter().map(|(k,v)| (v,k)).collect();
        let mut coords_diffs = Vec::new();
        for (id, light) in (1_i32..).zip(coord_lights) {
            let light_coords = switched_grid.get(&id.to_string()).unwrap();
            coords_diffs.push((light.0 - light_coords.0, light.1 - light_coords.1));
        }
        if coords_diffs.windows(2).all(|w| w[0] == w[1]) {
            let coord_dif = coords_diffs.pop().unwrap();
            let coord_2026 = switched_grid.get("2026").unwrap();
            let coord_2026_upd = (coord_2026.0 + coord_dif.0, coord_2026.1 + coord_dif.1);
            println!("Part 2: 2026 -> ({}, {})", coord_2026_upd.0, coord_2026_upd.1);
            break;
        }
    }
}

fn all_orientations<V: Clone>(grid: &Grid<V>, size: i32) -> [Grid<V>; 8] {
    let max = size - 1;
    let mut out: [Grid<V>; 8] = std::array::from_fn(|_| HashMap::with_capacity(grid.len()));

    for (&(x, y), id) in grid {
        let transforms: [Coord; 8] = [
            (x, y),               // 0°
            (max - y, x),         // 90°
            (max - x, max - y),   // 180°
            (y, max - x),         // 270°
            (max - x, y),         // gespiegelt + 0°
            (max - y, max - x),   // gespiegelt + 90°
            (x, max - y),         // gespiegelt + 180°
            (y, x),               // gespiegelt + 270°
        ];

        for (i, coord) in transforms.into_iter().enumerate() {
            out[i].insert(coord, id.clone());
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let test = 10;
        println!("{}", test);
    }
}