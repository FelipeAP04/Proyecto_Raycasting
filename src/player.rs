// player.rs

use raylib::prelude::*;
use std::f32::consts::PI;
use crate::maze::Maze;

pub struct Player {
    pub pos: Vector2,
    pub a: f32,
    pub fov: f32, // field of view
}

fn is_valid_position(maze: &Maze, x: f32, y: f32, block_size: usize) -> bool {
    // Convert world coordinates to maze coordinates
    let maze_x = (x / block_size as f32) as usize;
    let maze_y = (y / block_size as f32) as usize;
    
    // Check bounds
    if maze_y >= maze.len() || maze_x >= maze[0].len() {
        return false;
    }
    
    // Check if the cell is walkable (space character or goal 'g')
    let cell = maze[maze_y][maze_x];
    cell == ' ' || cell == 'g'
}

fn can_move_to(maze: &Maze, _current_pos: Vector2, new_pos: Vector2, block_size: usize, player_radius: f32) -> bool {
    // Check multiple points around the player's radius to prevent clipping through walls
    let check_points = [
        Vector2::new(new_pos.x + player_radius, new_pos.y + player_radius),
        Vector2::new(new_pos.x - player_radius, new_pos.y + player_radius),
        Vector2::new(new_pos.x + player_radius, new_pos.y - player_radius),
        Vector2::new(new_pos.x - player_radius, new_pos.y - player_radius),
        Vector2::new(new_pos.x, new_pos.y), // Center point
    ];
    
    // All check points must be in valid positions
    for point in &check_points {
        if !is_valid_position(maze, point.x, point.y, block_size) {
            return false;
        }
    }
    
    true
}

pub fn check_goal_reached(player: &Player, maze: &Maze, block_size: usize) -> bool {
    // Convert player position to maze coordinates
    let maze_x = (player.pos.x / block_size as f32) as usize;
    let maze_y = (player.pos.y / block_size as f32) as usize;
    
    // Check bounds
    if maze_y >= maze.len() || maze_x >= maze[0].len() {
        return false;
    }
    
    // Check if player is on a goal tile
    maze[maze_y][maze_x] == 'g'
}

pub fn process_events(player: &mut Player, rl: &RaylibHandle, maze: &Maze, block_size: usize) {
    const MOVE_SPEED: f32 = 10.0;
    const ROTATION_SPEED: f32 = PI / 10.0;
    const PLAYER_RADIUS: f32 = 15.0; // Player collision radius

    // Rotation doesn't need collision checking
    if rl.is_key_down(KeyboardKey::KEY_LEFT) {
        player.a += ROTATION_SPEED;
    }
    if rl.is_key_down(KeyboardKey::KEY_RIGHT) {
        player.a -= ROTATION_SPEED;
    }
    
    // Movement with collision detection
    if rl.is_key_down(KeyboardKey::KEY_DOWN) {
        let new_x = player.pos.x - MOVE_SPEED * player.a.cos();
        let new_y = player.pos.y - MOVE_SPEED * player.a.sin();
        let new_pos = Vector2::new(new_x, new_y);
        
        if can_move_to(maze, player.pos, new_pos, block_size, PLAYER_RADIUS) {
            player.pos = new_pos;
        }
    }
    if rl.is_key_down(KeyboardKey::KEY_UP) {
        let new_x = player.pos.x + MOVE_SPEED * player.a.cos();
        let new_y = player.pos.y + MOVE_SPEED * player.a.sin();
        let new_pos = Vector2::new(new_x, new_y);
        
        if can_move_to(maze, player.pos, new_pos, block_size, PLAYER_RADIUS) {
            player.pos = new_pos;
        }
    }
}
