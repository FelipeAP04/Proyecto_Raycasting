// main.rs
#![allow(unused_imports)]
#![allow(dead_code)]

mod line;
mod framebuffer;
mod maze;
mod caster;
mod player;
mod texture;
mod sprite;

// Texture configuration constants
const TEXTURE_REPEAT_X: f32 = 1.0; // How many times to repeat texture horizontally (1.0 = fit once, 2.0 = repeat twice)
const TEXTURE_REPEAT_Y: f32 = 1.0; // How many times to repeat texture vertically (1.0 = fit once, 2.0 = repeat twice)

use line::line;
use maze::{Maze,load_maze};
use caster::{cast_ray, Intersect};
use framebuffer::Framebuffer;
use player::{Player, process_events, check_goal_reached};
use texture::{TextureManager, MazeType};
use sprite::{Enemy, draw_sprite, create_university_sprites, create_starship_sprites};

use raylib::prelude::*;
use std::thread;
use std::time::{Duration, Instant};
use std::f32::consts::PI;

// Game state enum
#[derive(PartialEq, Debug)]
enum GameState {
    WelcomeScreen,
    Playing,
    Finished,
}

// Menu option enum
#[derive(PartialEq, Clone, Copy)]
enum MenuOption {
    MazeUniversity,
    MazeStarship,
    Exit,
}

fn cell_to_color(cell: char) -> Color {
  match cell {
    '+' => {
      return Color::YELLOW;
    },
    '-' => {
      return Color::RAYWHITE;
    },
    '|' => {
      return Color::RAYWHITE;
    },
    'g' => {
      return Color::ORANGE;
    },
    'c' => {
      return Color::YELLOW;
    },
    'b' => {
      return Color::YELLOW;
    },
    _ => {
      return Color::WHITE;
    },
  }
}

fn draw_cell(
  framebuffer: &mut Framebuffer,
  xo: usize,
  yo: usize,
  block_size: usize,
  cell: char,
) {
  if cell == ' ' {
    return;
  }
  let color = cell_to_color(cell);
  framebuffer.set_current_color(color);

  for x in xo..xo + block_size {
    for y in yo..yo + block_size {
      framebuffer.set_pixel(x as u32, y as u32);
    }
  }
}

pub fn render_maze(
  framebuffer: &mut Framebuffer,
  maze: &Maze,
  block_size: usize,
  player: &Player,
) {
  for (row_index, row) in maze.iter().enumerate() {
    for (col_index, &cell) in row.iter().enumerate() {
      let xo = col_index * block_size;
      let yo = row_index * block_size;
      draw_cell(framebuffer, xo, yo, block_size, cell);
    }
  }

  framebuffer.set_current_color(Color::WHITESMOKE);

  // draw what the player sees
  let num_rays = 5;
  for i in 0..num_rays {
    let current_ray = i as f32 / num_rays as f32; // current ray divided by total rays
    let a = player.a - (player.fov / 2.0) + (player.fov * current_ray);
    cast_ray(framebuffer, &maze, &player, a, block_size, true);
  }
}

fn render_minimap(
  framebuffer: &mut Framebuffer,
  maze: &Maze,
  player: &Player,
  sprites: &[Enemy],
  minimap_size: usize,
  offset_x: usize,
  offset_y: usize,
) {
  let minimap_block_size = minimap_size / maze[0].len().max(maze.len());
  
  // Draw minimap background (semi-transparent dark background)
  framebuffer.set_current_color(Color::new(0, 0, 0, 180));
  for x in offset_x..offset_x + minimap_size {
    for y in offset_y..offset_y + minimap_size {
      if x < framebuffer.width as usize && y < framebuffer.height as usize {
        framebuffer.set_pixel(x as u32, y as u32);
      }
    }
  }
  
  // Draw maze cells
  for (row_index, row) in maze.iter().enumerate() {
    for (col_index, &cell) in row.iter().enumerate() {
      let xo = offset_x + col_index * minimap_block_size;
      let yo = offset_y + row_index * minimap_block_size;
      
      if cell != ' ' {
        let color = cell_to_color(cell);
        framebuffer.set_current_color(color);
        
        for x in xo..xo + minimap_block_size {
          for y in yo..yo + minimap_block_size {
            if x < framebuffer.width as usize && y < framebuffer.height as usize {
              framebuffer.set_pixel(x as u32, y as u32);
            }
          }
        }
      }
    }
  }
  
  // Draw player position
  let player_minimap_x = offset_x + (player.pos.x as usize / 100) * minimap_block_size;
  let player_minimap_y = offset_y + (player.pos.y as usize / 100) * minimap_block_size;
  
  framebuffer.set_current_color(Color::RED);
  
  // Draw player as a small circle (3x3 pixels)
  for dx in -1..=1 {
    for dy in -1..=1 {
      let px = (player_minimap_x as i32 + dx) as usize;
      let py = (player_minimap_y as i32 + dy) as usize;
      if px < framebuffer.width as usize && py < framebuffer.height as usize {
        framebuffer.set_pixel(px as u32, py as u32);
      }
    }
  }
  
  // Draw player direction indicator
  framebuffer.set_current_color(Color::YELLOW);
  let direction_length = minimap_block_size as f32 * 0.8;
  let end_x = player_minimap_x as f32 + direction_length * player.a.cos();
  let end_y = player_minimap_y as f32 + direction_length * player.a.sin();
  
  // Simple line drawing for direction
  let steps = direction_length as i32;
  for i in 0..steps {
    let t = i as f32 / steps as f32;
    let x = (player_minimap_x as f32 + t * (end_x - player_minimap_x as f32)) as usize;
    let y = (player_minimap_y as f32 + t * (end_y - player_minimap_y as f32)) as usize;
    if x < framebuffer.width as usize && y < framebuffer.height as usize {
      framebuffer.set_pixel(x as u32, y as u32);
    }
  }
  
  // Draw sprites on minimap
  framebuffer.set_current_color(Color::GREEN);
  for sprite in sprites {
    let sprite_minimap_x = offset_x + (sprite.x as usize / 100) * minimap_block_size;
    let sprite_minimap_y = offset_y + (sprite.y as usize / 100) * minimap_block_size;
    
    // Draw sprite as a small square (2x2 pixels)
    for dx in 0..2 {
      for dy in 0..2 {
        let px = sprite_minimap_x + dx;
        let py = sprite_minimap_y + dy;
        if px < framebuffer.width as usize && py < framebuffer.height as usize {
          framebuffer.set_pixel(px as u32, py as u32);
        }
      }
    }
  }
}

fn render_fps_text(
  framebuffer: &mut Framebuffer,
  fps: u32,
  x: usize,
  y: usize,
) {
  framebuffer.set_current_color(Color::WHITE);
  
  // Simple bitmap font - just draw basic numbers
  let fps_string = format!("FPS: {}", fps);
  let char_width = 6;
  let char_height = 8;
  
  for (i, c) in fps_string.chars().enumerate() {
    let char_x = x + i * char_width;
    render_char(framebuffer, c, char_x, y, char_width, char_height);
  }
}

fn render_char(
  framebuffer: &mut Framebuffer,
  c: char,
  x: usize,
  y: usize,
  _width: usize,
  _height: usize,
) {
  // Simple 5x7 bitmap patterns for basic characters
  let pattern = match c {
    'F' => [
      0b11111,
      0b10000,
      0b10000,
      0b11110,
      0b10000,
      0b10000,
      0b10000,
    ],
    'P' => [
      0b11110,
      0b10001,
      0b10001,
      0b11110,
      0b10000,
      0b10000,
      0b10000,
    ],
    'S' => [
      0b01111,
      0b10000,
      0b10000,
      0b01110,
      0b00001,
      0b00001,
      0b11110,
    ],
    'A' => [
      0b01110,
      0b10001,
      0b10001,
      0b11111,
      0b10001,
      0b10001,
      0b10001,
    ],
    'C' => [
      0b01110,
      0b10001,
      0b10000,
      0b10000,
      0b10000,
      0b10001,
      0b01110,
    ],
    'E' => [
      0b11111,
      0b10000,
      0b10000,
      0b11110,
      0b10000,
      0b10000,
      0b11111,
    ],
    'L' => [
      0b10000,
      0b10000,
      0b10000,
      0b10000,
      0b10000,
      0b10000,
      0b11111,
    ],
    'M' => [
      0b10001,
      0b11011,
      0b10101,
      0b10001,
      0b10001,
      0b10001,
      0b10001,
    ],
    'U' => [
      0b10001,
      0b10001,
      0b10001,
      0b10001,
      0b10001,
      0b10001,
      0b01110,
    ],
    'I' => [
      0b01110,
      0b00100,
      0b00100,
      0b00100,
      0b00100,
      0b00100,
      0b01110,
    ],
    'y' => [
      0b00000,
      0b10001,
      0b10001,
      0b01111,
      0b00001,
      0b00001,
      0b01110,
    ],
    'a' => [
      0b00000,
      0b01110,
      0b00001,
      0b01111,
      0b10001,
      0b10001,
      0b01111,
    ],
    'u' => [
      0b00000,
      0b10001,
      0b10001,
      0b10001,
      0b10001,
      0b10001,
      0b01111,
    ],
    's' => [
      0b00000,
      0b01111,
      0b10000,
      0b01110,
      0b00001,
      0b00001,
      0b11110,
    ],
    'e' => [
      0b00000,
      0b01110,
      0b10001,
      0b11111,
      0b10000,
      0b10001,
      0b01110,
    ],
    'l' => [
      0b01100,
      0b00100,
      0b00100,
      0b00100,
      0b00100,
      0b00100,
      0b01110,
    ],
    'i' => [
      0b00100,
      0b00000,
      0b01100,
      0b00100,
      0b00100,
      0b00100,
      0b01110,
    ],
    'c' => [
      0b00000,
      0b01110,
      0b10001,
      0b10000,
      0b10000,
      0b10001,
      0b01110,
    ],
    ':' => [
      0b00000,
      0b01100,
      0b01100,
      0b00000,
      0b01100,
      0b01100,
      0b00000,
    ],
    '/' => [
      0b00001,
      0b00010,
      0b00100,
      0b00100,
      0b01000,
      0b10000,
      0b10000,
    ],
    ' ' => [0; 7],
    '0' => [
      0b01110,
      0b10001,
      0b10011,
      0b10101,
      0b11001,
      0b10001,
      0b01110,
    ],
    '1' => [
      0b00100,
      0b01100,
      0b00100,
      0b00100,
      0b00100,
      0b00100,
      0b01110,
    ],
    '2' => [
      0b01110,
      0b10001,
      0b00001,
      0b00110,
      0b01000,
      0b10000,
      0b11111,
    ],
    '3' => [
      0b01110,
      0b10001,
      0b00001,
      0b00110,
      0b00001,
      0b10001,
      0b01110,
    ],
    '4' => [
      0b00010,
      0b00110,
      0b01010,
      0b10010,
      0b11111,
      0b00010,
      0b00010,
    ],
    '5' => [
      0b11111,
      0b10000,
      0b11110,
      0b00001,
      0b00001,
      0b10001,
      0b01110,
    ],
    '6' => [
      0b01110,
      0b10000,
      0b10000,
      0b11110,
      0b10001,
      0b10001,
      0b01110,
    ],
    '7' => [
      0b11111,
      0b00001,
      0b00010,
      0b00100,
      0b01000,
      0b10000,
      0b10000,
    ],
    '8' => [
      0b01110,
      0b10001,
      0b10001,
      0b01110,
      0b10001,
      0b10001,
      0b01110,
    ],
    '9' => [
      0b01110,
      0b10001,
      0b10001,
      0b01111,
      0b00001,
      0b00001,
      0b01110,
    ],
    _ => [0; 7], // Default empty pattern
  };
  
  for (row, &line) in pattern.iter().enumerate() {
    for col in 0..5 {
      if (line >> (4 - col)) & 1 == 1 {
        let px = x + col;
        let py = y + row;
        if px < framebuffer.width as usize && py < framebuffer.height as usize {
          framebuffer.set_pixel(px as u32, py as u32);
        }
      }
    }
  }
}

fn render_music_info(
  framebuffer: &mut Framebuffer,
  x: usize,
  y: usize,
  music_available: bool,
) {
  framebuffer.set_current_color(Color::WHITE);
  
  // Display music controls info
  let info_text = if music_available {
    "Music: Available (SPACE for info)"
  } else {
    "Music: No file found"
  };
  let char_width = 6;
  
  for (i, c) in info_text.chars().enumerate() {
    let char_x = x + i * char_width;
    render_char(framebuffer, c, char_x, y, char_width, 8);
  }
}

fn render_world(
  framebuffer: &mut Framebuffer,
  maze: &Maze,
  block_size: usize,
  player: &Player,
  texture_manager: &TextureManager,
  maze_type: MazeType,
) {
  let num_rays = framebuffer.width;

  // let hw = framebuffer.width as f32 / 2.0;   // precalculated half width
  let hh = framebuffer.height as f32 / 2.0;  // precalculated half height

  for i in 0..num_rays {
    let current_ray = i as f32 / num_rays as f32; // current ray divided by total rays
    let a = player.a - (player.fov / 2.0) + (player.fov * current_ray);
    let intersect = cast_ray(framebuffer, &maze, &player, a, block_size, false);

    // Calculate the height of the stake
    let distance_to_wall = intersect.distance.max(1.0); // Prevent division by zero
    let distance_to_projection_plane = 200.0; // how far is the "player" from the "camera" - increased for taller walls
    // this ratio doesn't really matter as long as it is a function of distance
    let stake_height = (hh / distance_to_wall) * distance_to_projection_plane;

    // Calculate the position to draw the stake with safety bounds
    let stake_top = ((hh - (stake_height / 2.0)) as usize).min(framebuffer.height as usize);
    let stake_bottom = ((hh + (stake_height / 2.0)) as usize).min(framebuffer.height as usize);

    // Render ceiling with different colors based on maze type
    let ceiling_color = match maze_type {
        MazeType::University => Color::new(180, 180, 180, 255), // Concrete light gray for university
        MazeType::Starship => Color::new(19, 30, 17, 255),      // Dark green for starship
    };
    framebuffer.set_current_color(ceiling_color);
    for y in 0..stake_top {
      framebuffer.set_pixel(i, y as u32);
    }

    // Texture mapping calculations - get actual texture dimensions
    let (texture_width, texture_height) = texture_manager.get_texture_dimensions(intersect.impact, maze_type);
    
    // Calculate which part of the wall was hit (0.0 to 1.0 across the wall)
    let hit_offset = if intersect.hit_x % block_size as f32 > intersect.hit_y % block_size as f32 {
        (intersect.hit_x % block_size as f32) / block_size as f32
    } else {
        (intersect.hit_y % block_size as f32) / block_size as f32
    };
    
    // Clamp hit_offset to valid range
    let hit_offset = hit_offset.clamp(0.0, 1.0);
    
    // Scale the texture to fit nicely on the wall (repeat/tile if necessary)
    let texture_repeat_x = TEXTURE_REPEAT_X; // Number of times to repeat texture horizontally
    let texture_repeat_y = TEXTURE_REPEAT_Y; // Number of times to repeat texture vertically

    // Draw the textured stake (walls)
    for y in stake_top..stake_bottom {
      // Calculate texture coordinates that properly tile the texture
      let u = (hit_offset * texture_repeat_x) % 1.0; // U coordinate (0.0 to 1.0)
      let tx = (u * texture_width as f32) as u32;
      
      // Calculate texture y coordinate (scale and tile)
      let v = if stake_bottom > stake_top {
        let wall_progress = (y - stake_top) as f32 / (stake_bottom - stake_top) as f32;
        let wall_progress = wall_progress.clamp(0.0, 1.0);
        (wall_progress * texture_repeat_y) % 1.0 // V coordinate (0.0 to 1.0)
      } else {
        0.0
      };
      let ty = (v * texture_height as f32) as u32;
      
      // Get the texture pixel color using the character that was hit
      let texture_color = texture_manager.get_pixel_color(intersect.impact, tx, ty, maze_type);
      framebuffer.set_current_color(texture_color);
      framebuffer.set_pixel(i, y as u32);
    }

    // Render floor with different colors based on maze type
    let floor_color = match maze_type {
        MazeType::University => Color::new(85, 75, 65, 255), // Polished stone dark brown for university
        MazeType::Starship => Color::new(0, 0, 0, 255),      // Black for starship
    };
    framebuffer.set_current_color(floor_color);
    for y in stake_bottom..framebuffer.height as usize {
      framebuffer.set_pixel(i, y as u32);
    }
  }
}

fn render_welcome_screen(d: &mut RaylibDrawHandle, selected_option: MenuOption) {
    d.clear_background(Color::new(20, 20, 40, 255));
    
    // Title
    let title = "RAYCASTER MAZE";
    let title_size = 40;
    d.draw_text(title, 400, 200, title_size, Color::WHITE);
    
    // Subtitle
    let subtitle = "Welcome to the 3D Maze Experience";
    let subtitle_size = 20;
    d.draw_text(subtitle, 420, 260, subtitle_size, Color::LIGHTGRAY);
    
    // Menu options
    let university_color = if selected_option == MenuOption::MazeUniversity { Color::YELLOW } else { Color::WHITE };
    let starship_color = if selected_option == MenuOption::MazeStarship { Color::YELLOW } else { Color::WHITE };
    let exit_color = if selected_option == MenuOption::Exit { Color::YELLOW } else { Color::WHITE };
    
    d.draw_text("1. Maze 1: University", 500, 380, 30, university_color);
    d.draw_text("2. Maze 2: Starship", 500, 430, 30, starship_color);
    d.draw_text("3. Exit Game", 500, 480, 30, exit_color);
    
    // Instructions
    d.draw_text("Use 1, 2, and 3 keys to select, ENTER to confirm", 430, 550, 20, Color::LIGHTGRAY);
    d.draw_text("In game: Arrow keys to move, M to toggle minimap", 420, 580, 20, Color::LIGHTGRAY);
    d.draw_text("ESC to return to main menu", 520, 610, 20, Color::LIGHTGRAY);
}

fn render_finish_screen(d: &mut RaylibDrawHandle, maze_type: MazeType) {
    let background_color = match maze_type {
        MazeType::University => Color::new(20, 40, 60, 255),  // Dark blue for university
        MazeType::Starship => Color::new(20, 60, 20, 255),   // Dark green for starship
    };
    
    d.clear_background(background_color);
    
    let screen_width = d.get_screen_width();
    let screen_height = d.get_screen_height();
    
    // Title
    let title = match maze_type {
        MazeType::University => "YOU ARRIVED TO CLASS ON TIME!",
        MazeType::Starship => "STARSHIP MAZE COMPLETED!",
    };
    
    let title_font_size = 48;
    let title_width = title.len() as i32 * title_font_size / 2; // Approximate width
    d.draw_text(
        title,
        (screen_width - title_width) / 2,
        screen_height / 3,
        title_font_size,
        Color::WHITE,
    );
    
    // Congratulations message
    let congrats = "CONGRATULATIONS!";
    let congrats_font_size = 36;
    let congrats_width = congrats.len() as i32 * congrats_font_size / 2; // Approximate width
    d.draw_text(
        congrats,
        (screen_width - congrats_width) / 2,
        screen_height / 2,
        congrats_font_size,
        Color::GOLD,
    );
    
    // Instructions
    let instructions = "Press ENTER or ESC to return to menu";
    let instr_font_size = 24;
    let instr_width = instructions.len() as i32 * instr_font_size / 2; // Approximate width
    d.draw_text(
        instructions,
        (screen_width - instr_width) / 2,
        screen_height * 2 / 3,
        instr_font_size,
        Color::LIGHTGRAY,
    );
    
    // Achievement message
    let achievement = match maze_type {
        MazeType::University => "You successfully navigated the academic halls!",
        MazeType::Starship => "You've reached the alien core!",
    };
    
    let achieve_font_size = 20;
    let achieve_width = achievement.len() as i32 * achieve_font_size / 2; // Approximate width
    d.draw_text(
        achievement,
        (screen_width - achieve_width) / 2,
        screen_height / 2 + 60,
        achieve_font_size,
        Color::RAYWHITE,
    );
}

fn main() {
  println!("Starting raycaster...");
  let window_width = 1300;
  let window_height = 900;
  let block_size = 100;

  println!("Creating window...");
  let (mut window, raylib_thread) = raylib::init()
    .size(window_width, window_height)
    .title("Raycaster Example")
    .log_level(TraceLogLevel::LOG_WARNING)
    .build();

  println!("Window created successfully");
  
  // Check for background music file
  let background_music_path = "assets/audio/background_music.wav";
  let background_music_available = std::path::Path::new(background_music_path).exists();
  
  if background_music_available {
    println!("Background music file found: {}", background_music_path);
    println!("Note: Audio playback requires additional raylib audio setup.");
    println!("The music file is ready but audio implementation depends on raylib version.");
  } else {
    println!("Background music file not found at: {}", background_music_path);
  }
  
  let mut framebuffer = Framebuffer::new(window_width as u32, window_height as u32);
  framebuffer.set_background_color(Color::new(50, 50, 100, 255));

  // Initialize texture managers for both maze types (will be loaded as needed)
  println!("Initializing texture manager variables...");
  let mut texture_manager_university: Option<TextureManager> = None;
  let mut texture_manager_starship: Option<TextureManager> = None;
  
  println!("Creating player...");
  let mut player = Player {
    pos: Vector2::new(150.0, 450.0), // Leftmost position, below 'c' and next to '|'
    a: 0.0, // Face +x direction (right/east)
    fov: PI / 3.0,
  };

  // Game state variables
  let mut game_state = GameState::WelcomeScreen;
  let mut selected_option = MenuOption::MazeUniversity;
  let mut current_maze_type = MazeType::University;

  // Load both mazes
  let maze_university = load_maze("maze.txt");
  let maze_starship = load_maze("maze_starship.txt");
  
  // Create sprite collections for both mazes
  let university_sprites = create_university_sprites();
  let starship_sprites = create_starship_sprites();
  
  // Current maze and sprites references
  let mut current_maze = &maze_university;
  let mut current_sprites = &university_sprites;
  let mut frame_count = 0u32;
  let mut last_fps_time = Instant::now();
  let mut current_fps = 0u32;

  println!("About to enter main game loop...");
  
  while !window.window_should_close() {
    match game_state {
      GameState::WelcomeScreen => {
        // Audio continues playing automatically for Sound objects
        
        // Handle welcome screen input
        if window.is_key_pressed(KeyboardKey::KEY_ONE) {
          selected_option = MenuOption::MazeUniversity;
        }
        if window.is_key_pressed(KeyboardKey::KEY_TWO) {
          selected_option = MenuOption::MazeStarship;
        }
        if window.is_key_pressed(KeyboardKey::KEY_THREE) {
          selected_option = MenuOption::Exit;
        }
        if window.is_key_pressed(KeyboardKey::KEY_ENTER) {
          match selected_option {
            MenuOption::MazeUniversity => {
              current_maze_type = MazeType::University;
              current_maze = &maze_university;
              current_sprites = &university_sprites;
              // Set university starting position - near the classroom entrance
              player.pos = Vector2::new(250.0, 350.0);
              // Initialize university texture manager if not already done
              if texture_manager_university.is_none() {
                texture_manager_university = Some(TextureManager::new(&mut window, &raylib_thread));
              }
              game_state = GameState::Playing;
            }
            MenuOption::MazeStarship => {
              current_maze_type = MazeType::Starship;
              current_maze = &maze_starship;
              current_sprites = &starship_sprites;
              // Set Starship starting position - in a valid empty space
              player.pos = Vector2::new(150.0, 350.0);
              // Initialize Starship texture manager if not already done
              if texture_manager_starship.is_none() {
                texture_manager_starship = Some(TextureManager::new(&mut window, &raylib_thread));
              }
              game_state = GameState::Playing;
            }
            MenuOption::Exit => {
              break; // Exit the game loop
            }
          }
        }

        // Render welcome screen
        {
          let mut d = window.begin_drawing(&raylib_thread);
          render_welcome_screen(&mut d, selected_option);
        }
      }
      GameState::Playing => {
        // Audio continues playing automatically for Sound objects
        
        
        // 1. clear framebuffer
        framebuffer.clear();

        // 2. move the player on user input
        process_events(&mut player, &window, current_maze, block_size);

        // Check if player reached the goal
        if check_goal_reached(&player, current_maze, block_size) {
          game_state = GameState::Finished;
        }

        // Music controls - placeholder for audio implementation
        if window.is_key_pressed(KeyboardKey::KEY_SPACE) {
          if background_music_available {
            println!("SPACE pressed! Music file is available for playback.");
          } else {
            println!("SPACE pressed! No music file available.");
          }
        }

        // ESC key to return to welcome screen
        if window.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
          game_state = GameState::WelcomeScreen;
        }

        let mut mode = "3D";

        if window.is_key_down(KeyboardKey::KEY_M) {
          mode = if mode == "2D" { "3D" } else { "2D" };
        }

        // 3. draw stuff
        if mode == "2D" {
          render_maze(&mut framebuffer, current_maze, block_size, &player);
        } else {
          // Get the appropriate texture manager based on current maze type
          let texture_manager = match current_maze_type {
            MazeType::University => texture_manager_university.as_ref().unwrap(),
            MazeType::Starship => texture_manager_starship.as_ref().unwrap(),
          };
          
          render_world(&mut framebuffer, current_maze, block_size, &player, texture_manager, current_maze_type);
          
          // Render sprites after world rendering but before minimap
          for enemy in current_sprites {
            draw_sprite(&mut framebuffer, &player, enemy, texture_manager, current_maze_type);
          }
          
          // Add minimap in the top-right corner in 3D mode
          let minimap_size = 200usize; // Size of the minimap
          let offset_x = (window_width - minimap_size as i32 - 20) as usize; // 20 pixels from right edge
          let offset_y = 20usize; // 20 pixels from top edge
          render_minimap(&mut framebuffer, current_maze, &player, current_sprites, minimap_size, offset_x, offset_y);
          
          // Add FPS counter below the minimap
          let fps_y = offset_y + minimap_size + 10; // 10 pixels below minimap
          render_fps_text(&mut framebuffer, current_fps, offset_x, fps_y);
          
          // Add music controls info below FPS
          let music_info_y = fps_y + 20; // 20 pixels below FPS
          render_music_info(&mut framebuffer, offset_x, music_info_y, background_music_available);
        }

        // 4. swap buffers
        framebuffer.swap_buffers(&mut window, &raylib_thread);

        // FPS calculation
        frame_count += 1;
        let now = Instant::now();
        if now.duration_since(last_fps_time).as_secs() >= 1 {
          current_fps = frame_count;
          frame_count = 0;
          last_fps_time = now;
        }

        thread::sleep(Duration::from_millis(16));
      }
      GameState::Finished => {
        // Audio continues playing automatically for Sound objects
        
        // Check input before beginning drawing
        if window.is_key_pressed(KeyboardKey::KEY_ESCAPE) || window.is_key_pressed(KeyboardKey::KEY_ENTER) {
          game_state = GameState::WelcomeScreen;
        }
        
        // Handle finish screen
        let mut d = window.begin_drawing(&raylib_thread);
        render_finish_screen(&mut d, current_maze_type);
      }
    }
  }
}



