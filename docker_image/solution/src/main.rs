use std::io::{self, BufRead, Write};

fn main() {
    let stderr = io::stderr();
    let mut stderr_handle = stderr.lock();
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Read player info
    if let Some(Ok(first_line)) = lines.next() {
        if first_line.starts_with("$$$ exec") {
            // Extract player number, e.g., p1 or p2
            let player = first_line.split_whitespace().nth(2).unwrap_or("");
            writeln!(stderr_handle, "Player: {}", player).unwrap();
        }
    }

    // Skip until we find the Anfield header
    let mut anfield_header = String::new();
    while let Some(Ok(line)) = lines.next() {
        if line.starts_with("Anfield") {
            anfield_header = line;
            break;
        }
    }
    writeln!(stderr_handle, "Anfield header: {}", anfield_header).unwrap();

    // Parse Anfield dimensions
    let parts: Vec<&str> = anfield_header.split_whitespace().collect();
    if parts.len() < 3 {
        writeln!(stderr_handle, "Invalid Anfield header").unwrap();
        return;
    }
    let _cols: usize = parts[1].parse().unwrap_or(0);
    let _rows: usize = parts[2].parse().unwrap_or(0);
    writeln!(stderr_handle, "Rows: {}, Cols: {}", _rows, _cols).unwrap();

    // Skip the column indices line
    if let Some(Ok(_)) = lines.next() {}

    // Read the grid lines
    let mut grid = Vec::new();
    for _ in 0.._rows {
        if let Some(Ok(line)) = lines.next() {
            // Skip the row number and take only the grid part
            if line.len() > 3 {
                grid.push(line[3..].to_string());
            }
        }
    }
    writeln!(stderr_handle, "Grid: {:?}", grid).unwrap();

    // Read the piece header
    let piece_header = lines.next().unwrap().unwrap();
    let piece_parts: Vec<&str> = piece_header.split_whitespace().collect();
    if piece_parts.len() < 3 {
        writeln!(stderr_handle, "Invalid Piece header").unwrap();
        return;
    }
    let piece_rows: usize = piece_parts[1].parse().unwrap_or(0);
    let piece_cols: usize = piece_parts[2].parse().unwrap_or(0);
    writeln!(stderr_handle, "Piece: {}x{}", piece_rows, piece_cols).unwrap();

    // Read the piece
    let mut piece = Vec::new();
    for _ in 0..piece_rows {
        if let Some(Ok(line)) = lines.next() {
            piece.push(line);
        }
    }
    // TODO: Implement logic to choose a move
    // For now, output a dummy move
    let mut found = false;
    let mut placement = (0, 0);
    'outer: for y in 0..(grid_rows as i32) {
        for x in 0..(grid_cols as i32) {
            if can_place_piece(&grid, &piece, player_char, opponent_char, x, y) {
                placement = (x, y);
                found = true;
                break 'outer;
            }
        }
    }

    if found {
        writeln!(stderr_handle, "Outputting move: {} {}", placement.0, placement.1).unwrap();
        println!("{} {}", placement.0, placement.1);
    } else {
        writeln!(stderr_handle, "Outputting move: 0 0").unwrap();
        println!("0 0");
    }
}

fn can_place_piece(grid: &[String], piece: &[String], player_char: char, opponent_char: char, x: i32, y: i32) -> bool {
    let piece_rows = piece.len() as i32;
    let piece_cols = piece[0].len() as i32;
    let grid_rows = grid.len() as i32;
    let grid_cols = grid[0].len() as i32;

    // Check if piece goes out of bounds
    if y < 0 || x < 0 || y + piece_rows > grid_rows || x + piece_cols > grid_cols {
        return false;
    }

    let mut overlap_count = 0;

    for py in 0..piece_rows {
        for px in 0..piece_cols {
            let grid_y = y + py;
            let grid_x = x + px;
            let grid_char = grid[grid_y as usize].chars().nth(grid_x as usize).unwrap();

            let piece_char = piece[py as usize].chars().nth(px as usize).unwrap();
            if piece_char != '.' {
                // Check for collision with opponent
                if grid_char == opponent_char {
                    return false;
                }
                // Count overlap with player
                if grid_char == player_char {
                    overlap_count += 1;
                }
            }
        }
    }

    // Must have exactly one overlap
    overlap_count == 1
}


