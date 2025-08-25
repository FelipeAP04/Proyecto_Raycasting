// caster.rs

use raylib::color::Color;

use crate::framebuffer::Framebuffer;
use crate::maze::Maze;
use crate::player::Player;

pub struct Intersect {
  pub distance: f32,
  pub impact: char,
  pub hit_x: f32,  // Hit coordinates for texture mapping
  pub hit_y: f32,
}

pub fn cast_ray(
  framebuffer: &mut Framebuffer,
  maze: &Maze,
  player: &Player,
  a: f32,
  block_size: usize,
  draw_line: bool,
) -> Intersect {
  let mut d = 0.0;
  let max_distance = 5000.0; // Maximum ray distance to prevent infinite loops

  framebuffer.set_current_color(Color::WHITESMOKE);

  loop {
    // Add safety check for maximum distance
    if d > max_distance {
      return Intersect{
        distance: max_distance,
        impact: '+', // Treat as wall
        hit_x: 0.0,
        hit_y: 0.0,
      };
    }

    let cos = d * a.cos();
    let sin = d * a.sin();
    let x = (player.pos.x + cos) as usize;
    let y = (player.pos.y + sin) as usize;

    let i = x / block_size;
    let j = y / block_size;

    // Add bounds checking to prevent index out of bounds
    if j >= maze.len() || i >= maze[0].len() {
      // Hit the boundary of the maze, treat as wall
      return Intersect{
        distance: d,
        impact: '+', // Use '+' as default wall character
        hit_x: (x % block_size) as f32,
        hit_y: (y % block_size) as f32,
      };
    }

    if maze[j][i] != ' ' && maze[j][i] != 'g' {
      // Calculate hit coordinates within the block for texture mapping
      let hitx = (x % block_size) as f32; // pixels within block on x-axis
      let hity = (y % block_size) as f32; // pixels within block on y-axis
      
      return Intersect{
        distance: d,
        impact: maze[j][i],
        hit_x: hitx,
        hit_y: hity,
      };
    }

    if draw_line {
      framebuffer.set_pixel(x as u32, y as u32);
    }

    d += 10.0;
  }
}



