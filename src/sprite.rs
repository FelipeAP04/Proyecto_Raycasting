// sprite.rs

use raylib::prelude::*;
use crate::framebuffer::Framebuffer;
use crate::player::Player;
use crate::texture::{TextureManager, MazeType};

const TRANSPARENT_COLOR: Color = Color::new(152, 0, 136, 255);

pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub sprite_char: char,
}

impl Enemy {
    pub fn new(x: f32, y: f32, sprite_char: char) -> Self {
        Enemy { x, y, sprite_char }
    }
}

pub fn draw_sprite(
    framebuffer: &mut Framebuffer,
    player: &Player,
    enemy: &Enemy,
    texture_manager: &TextureManager,
    maze_type: MazeType,
) {
    // Calculate angle from player to enemy
    let dx = enemy.x - player.pos.x;
    let dy = enemy.y - player.pos.y;
    let enemy_angle = dy.atan2(dx);
    
    // Normalize angle difference to [-PI, PI]
    let mut angle_diff = enemy_angle - player.a;
    while angle_diff > std::f32::consts::PI {
        angle_diff -= 2.0 * std::f32::consts::PI;
    }
    while angle_diff < -std::f32::consts::PI {
        angle_diff += 2.0 * std::f32::consts::PI;
    }
    
    // If enemy is outside player's FOV, skip drawing
    let half_fov = player.fov / 2.0;
    if angle_diff.abs() > half_fov {
        return;
    }
    
    // Distance from player to enemy
    let distance = (dx * dx + dy * dy).sqrt();
    if distance < 1.0 {
        return; // Too close, avoid division by zero
    }
    
    // Calculate sprite size on screen (scale inversely proportional to distance)
    let sprite_size = (framebuffer.height as f32 / distance * 100.0) as usize;
    if sprite_size == 0 {
        return;
    }
    
    // Calculate horizontal screen position (centered)
    let screen_center = framebuffer.width as f32 / 2.0;
    let fov_scale = framebuffer.width as f32 / player.fov;
    let screen_x = screen_center + angle_diff * fov_scale;
    
    // Calculate top-left corner of sprite on screen
    let start_x = (screen_x - sprite_size as f32 / 2.0) as i32;
    let start_y = (framebuffer.height as f32 / 2.0 - sprite_size as f32 / 2.0) as i32;
    
    // Clamp to screen bounds
    let end_x = (start_x + sprite_size as i32).min(framebuffer.width as i32);
    let end_y = (start_y + sprite_size as i32).min(framebuffer.height as i32);
    
    let start_x = start_x.max(0);
    let start_y = start_y.max(0);
    
    if start_x >= end_x || start_y >= end_y {
        return;
    }
    
    // Get texture dimensions for the sprite (for future use)
    let (_texture_width, _texture_height) = texture_manager.get_texture_dimensions(enemy.sprite_char, maze_type);
    let sprite_size_usize = sprite_size;
    
    for x in start_x..end_x {
        for y in start_y..end_y {
            // Map screen pixel to texture coordinates (assuming 128x128 texture)
            let tx = ((x - start_x) * 128 / sprite_size_usize as i32) as u32;
            let ty = ((y - start_y) * 128 / sprite_size_usize as i32) as u32;
            
            let color = texture_manager.get_pixel_color(enemy.sprite_char, tx, ty, maze_type);
            
            // Skip transparent pixels
            if color != TRANSPARENT_COLOR {
                framebuffer.set_current_color(color);
                framebuffer.set_pixel(x as u32, y as u32);
            }
        }
    }
}

// Create dummy sprites for testing
pub fn create_university_sprites() -> Vec<Enemy> {
    vec![
        Enemy::new(400.0, 300.0, 's'), // Use stairs texture as sprite in university
        Enemy::new(600.0, 200.0, 'e'), // Use elevator texture as sprite
    ]
}

pub fn create_starship_sprites() -> Vec<Enemy> {
    vec![
        Enemy::new(300.0, 250.0, 'c'), // Use control panel texture as sprite in starship
        Enemy::new(500.0, 400.0, 'b'), // Use alien core texture as sprite
    ]
}
