use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut board: Vec<Vec<char>> = Vec::new();
    let mut player_id = String::new();
    let mut input_lines = stdin.lock().lines();

    // Game loop - continue until no more input
    while let Some(line_result) = input_lines.next() {
        let line = line_result.expect("Failed to read line");

        if line.starts_with("$$$") {
            player_id = parse_player(&line);
        } else if line.starts_with("Anfield") {
            board = parse_grid(&mut input_lines, &line);
        } else if line.starts_with("Piece") {
            let tile = parse_tile(&mut input_lines, &line);
            
            // Find the best position and output it
            if let Some((x, y)) = find_best_position(&player_id, &board, &tile) {
                println!("{} {}", x, y);
            } else {
                println!("0 0");
            }
            // Continue the loop instead of breaking
        }
    }
}

fn parse_player(line: &str) -> String {
    if line.contains("p1") {
        "p1".to_string()
    } else {
        "p2".to_string()
    }
}

fn parse_grid(input_lines: &mut std::io::Lines<std::io::StdinLock>, line: &str) -> Vec<Vec<char>> {
    let mut board = Vec::new();
    // Parse dimensions from "Anfield 20 15:" format
    let parts: Vec<&str> = line.split_whitespace().collect();
    let _width: usize = parts[1].parse().unwrap_or(0);
    let height: usize = parts[2].trim_end_matches(':').parse().unwrap_or(0);
    // Skip the header line with column numbers
    if let Some(Ok(_)) = input_lines.next() {
        // Read the board rows
        for _ in 0..height {
            if let Some(Ok(row_line)) = input_lines.next() {
                // Use split to get the board row after the row number
                let row: Vec<char> = row_line.split_whitespace().nth(1).unwrap_or("").chars().collect();
                board.push(row);
            }
        }
    }
    board
}

fn parse_tile(input_lines: &mut std::io::Lines<std::io::StdinLock>, line: &str) -> Vec<Vec<char>> {
    let mut tile = Vec::new();
    // Parse dimensions from "Piece 4 2:" format
    let parts: Vec<&str> = line.split_whitespace().collect();
    let tile_height: usize = parts[2].trim_end_matches(':').parse().unwrap_or(0);
    // Read the tile rows
    for _ in 0..tile_height {
        if let Some(Ok(tile_line)) = input_lines.next() {
            let row: Vec<char> = tile_line.chars().collect();
            tile.push(row);
        }
    }
    tile
}

fn get_player_chars(player: &str) -> (char, char, char, char) {
    if player == "p1" {
        ('$', 's', '@', 'a') // enemy1, enemy2, ally1, ally2
    } else {
        ('@', 'a', '$', 's')
    }
}

fn can_place_tile(
    board: &[Vec<char>],
    tile: &[Vec<char>],
    start_x: usize,
    start_y: usize,
    ally1: char,
    ally2: char,
    enemy1: char,
    enemy2: char,
) -> bool {
    if board.is_empty() || tile.is_empty() {
        return false;
    }
    
    let board_height = board.len();
    let board_width = board[0].len();
    let tile_height = tile.len();
    let tile_width = if tile_height > 0 { tile[0].len() } else { 0 };
    
    let mut overlap_count = 0;
    
    for tile_y in 0..tile_height {
        for tile_x in 0..tile_width {
            // Only check positions where the tile has a piece
            if tile[tile_y][tile_x] == '#' || tile[tile_y][tile_x] == 'O' {
                let board_x = start_x + tile_x;
                let board_y = start_y + tile_y;
                
                // Check bounds
                if board_x >= board_width || board_y >= board_height {
                    return false;
                }
                
                let board_cell = board[board_y][board_x];
                
                // Check if overlapping with enemy
                if board_cell == enemy1 || board_cell == enemy2 {
                    return false;
                }
                
                // Count overlaps with our own pieces
                if board_cell == ally1 || board_cell == ally2 {
                    overlap_count += 1;
                }
            }
        }
    }
    
    // Must have exactly one overlap with our own territory
    overlap_count == 1
}

fn find_best_position(
    player: &str,
    board: &[Vec<char>],
    tile: &[Vec<char>],
) -> Option<(usize, usize)> {
    let (enemy1, enemy2, ally1, ally2) = get_player_chars(player);
    
    if board.is_empty() || tile.is_empty() {
        return None;
    }
    
    let board_height = board.len();
    let board_width = board[0].len();
    
    let mut best_score = i32::MIN;
    let mut best_position = None;
    
    // Try every position on the board
    for board_y in 0..board_height {
        for board_x in 0..board_width {
            if can_place_tile(board, tile, board_x, board_y, ally1, ally2, enemy1, enemy2) {
                let score = evaluate_position(board, tile, board_x, board_y, ally1, ally2, enemy1, enemy2);
                if score > best_score {
                    best_score = score;
                    best_position = Some((board_x, board_y));
                }
            }
        }
    }
    
    best_position
}

fn evaluate_position(
    board: &[Vec<char>],
    tile: &[Vec<char>],
    start_x: usize,
    start_y: usize,
    ally1: char,
    ally2: char,
    enemy1: char,
    enemy2: char,
) -> i32 {
    let mut score = 0;
    let tile_height = tile.len();
    let tile_width = if tile_height > 0 { tile[0].len() } else { 0 };
    let board_height = board.len();
    let board_width = board[0].len();
    
    let mut tiles_placed = 0;
    let mut enemy_adjacent_count = 0;
    let mut enemy_blocking_count = 0;
    
    for tile_y in 0..tile_height {
        for tile_x in 0..tile_width {
            if tile[tile_y][tile_x] == '#' || tile[tile_y][tile_x] == 'O' {
                tiles_placed += 1;
                let board_x = start_x + tile_x;
                let board_y = start_y + tile_y;
                
                // Distance to center (prefer expanding toward center)
                let center_x = board_width / 2;
                let center_y = board_height / 2;
                let distance_to_center = ((board_x as i32 - center_x as i32).abs() + 
                                        (board_y as i32 - center_y as i32).abs()) as i32;
                score -= distance_to_center / 2;
                
                // Check all 8 directions for strategic value
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        if dx == 0 && dy == 0 { continue; }
                        
                        let nx = board_x as i32 + dx;
                        let ny = board_y as i32 + dy;
                        
                        if nx >= 0 && ny >= 0 && ny < board_height as i32 && nx < board_width as i32 {
                            let cell = board[ny as usize][nx as usize];
                            
                            // Aggressive: get close to enemies
                            if cell == enemy1 || cell == enemy2 {
                                if dx.abs() + dy.abs() == 1 { // Adjacent (not diagonal)
                                    enemy_adjacent_count += 1;
                                    score += 100; // High bonus for being next to enemy
                                } else {
                                    score += 30; // Bonus for being near enemy
                                }
                            }
                            
                            // Defensive: block enemy expansion paths
                            if cell == '.' {
                                // Check if this empty space is near enemy
                                for dx2 in -1..=1 {
                                    for dy2 in -1..=1 {
                                        let nx2 = nx + dx2;
                                        let ny2 = ny + dy2;
                                        if nx2 >= 0 && ny2 >= 0 && ny2 < board_height as i32 && nx2 < board_width as i32 {
                                            let cell2 = board[ny2 as usize][nx2 as usize];
                                            if cell2 == enemy1 || cell2 == enemy2 {
                                                enemy_blocking_count += 1;
                                                score += 50; // Bonus for blocking enemy expansion
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    
    // Heavy bonus for placing more tiles
    score += tiles_placed * 200;
    
    // Extra bonus for positions that are both aggressive and defensive
    if enemy_adjacent_count > 0 && enemy_blocking_count > 0 {
        score += 150;
    }
    
    // Bonus for placing larger pieces (area control)
    if tiles_placed >= 3 {
        score += 75;
    }
    
    score
}