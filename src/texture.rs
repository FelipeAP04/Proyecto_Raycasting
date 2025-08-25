use raylib::prelude::*;
use std::collections::HashMap;
use std::slice;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub enum MazeType {
    University,
    Starship,
}

pub struct TextureManager {
    university_images: HashMap<char, Image>,       // Store images for pixel access
    university_textures: HashMap<char, Texture2D>, // Store GPU textures for rendering
    starship_images: HashMap<char, Image>,         // Store starship images
    starship_textures: HashMap<char, Texture2D>,   // Store starship textures
}

impl TextureManager {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        let mut university_images = HashMap::new();
        let mut university_textures = HashMap::new();
        let mut starship_images = HashMap::new();
        let mut starship_textures = HashMap::new();

        // University texture mappings
        let university_texture_files = vec![
            ('c', "assets/textures/university/classroom.png"),   // Classrooms
            ('b', "assets/textures/university/balcony.png"),     // Balconies
            ('w', "assets/textures/university/window.png"),      // Windows
            ('e', "assets/textures/university/elevator.png"),    // Elevators
            ('s', "assets/textures/university/stairs.png"),      // Stairs
            ('#', "assets/textures/university/classroom.png"),   // Default fallback
        ];

        // Starship texture mappings
        let starship_texture_files = vec![
            ('|', "assets/textures/starship/metal_wall.png"),    // Vertical metal walls
            ('-', "assets/textures/starship/metal_wall.png"),    // Horizontal metal walls
            ('c', "assets/textures/starship/control_panel.png"), // Control panels
            ('b', "assets/textures/starship/alien_core.png"),    // Alien core/bridge
            ('w', "assets/textures/starship/alien_window.png"),  // Alien windows
            ('e', "assets/textures/starship/energy_door.png"),   // Energy doors/elevators
            ('s', "assets/textures/starship/spaceship_floor.png"), // Spaceship floors (stairs)
            ('#', "assets/textures/starship/alien_tech.png"),    // Default alien tech
        ];

        // Load university textures
        for (ch, path) in university_texture_files {
            let image = Image::load_image(path).unwrap_or_else(|_| {
                println!("Warning: Could not load university image {}, generating fallback", path);
                Self::generate_fallback_image(ch, MazeType::University)
            });
            
            let texture = rl.load_texture(thread, path).unwrap_or_else(|_| {
                println!("Warning: Could not load university texture {}, using fallback", path);
                rl.load_texture_from_image(thread, &Self::generate_fallback_image(ch, MazeType::University))
                    .unwrap_or_else(|_| {
                        rl.load_texture_from_image(thread, &Image::gen_image_color(64, 64, Color::GRAY))
                            .unwrap()
                    })
            });
            
            university_images.insert(ch, image);
            university_textures.insert(ch, texture);
        }

        // Load starship textures
        for (ch, path) in starship_texture_files {
            let image = Image::load_image(path).unwrap_or_else(|_| {
                println!("Warning: Could not load starship image {}, generating fallback", path);
                Self::generate_fallback_image(ch, MazeType::Starship)
            });
            
            let texture = rl.load_texture(thread, path).unwrap_or_else(|_| {
                println!("Warning: Could not load starship texture {}, using fallback", path);
                rl.load_texture_from_image(thread, &Self::generate_fallback_image(ch, MazeType::Starship))
                    .unwrap_or_else(|_| {
                        rl.load_texture_from_image(thread, &Image::gen_image_color(64, 64, Color::DARKGRAY))
                            .unwrap()
                    })
            });
            
            starship_images.insert(ch, image);
            starship_textures.insert(ch, texture);
        }

        TextureManager { 
            university_images, 
            university_textures,
            starship_images,
            starship_textures 
        }
    }

    fn generate_fallback_image(ch: char, maze_type: MazeType) -> Image {
        let color = match (ch, maze_type) {
            // University colors
            ('|', MazeType::University) => Color::BROWN,        // Window frames
            ('-', MazeType::University) => Color::BEIGE,        // Balcony railings
            ('c', MazeType::University) => Color::LIGHTGRAY,    // Classroom walls
            ('b', MazeType::University) => Color::TAN,          // Balcony floors
            ('w', MazeType::University) => Color::SKYBLUE,      // Windows
            ('e', MazeType::University) => Color::DARKGRAY,     // Elevator doors
            ('s', MazeType::University) => Color::DARKBROWN,    // Stairs
            
            // Starship colors
            ('|', MazeType::Starship) => Color::DARKGRAY,      // Metal walls
            ('-', MazeType::Starship) => Color::DARKGRAY,      // Metal walls
            ('c', MazeType::Starship) => Color::BLUE,          // Control panels
            ('b', MazeType::Starship) => Color::PURPLE,        // Alien core
            ('w', MazeType::Starship) => Color::GREEN,         // Alien windows
            ('e', MazeType::Starship) => Color::ORANGE,        // Energy doors
            ('s', MazeType::Starship) => Color::GRAY,          // Spaceship floors
            
            // Default fallbacks
            ('#', _) => Color::GRAY,
            _ => Color::LIGHTGRAY,
        };
        Image::gen_image_color(64, 64, color)
    }

    pub fn get_pixel_color(&self, ch: char, tx: u32, ty: u32, maze_type: MazeType) -> Color {
        let images = match maze_type {
            MazeType::University => &self.university_images,
            MazeType::Starship => &self.starship_images,
        };
        
        if let Some(image) = images.get(&ch) {
            // Properly scale texture coordinates to the actual image size
            let img_width = image.width as u32;
            let img_height = image.height as u32;
            
            // Scale the coordinates to fit the entire texture
            let x = (tx % img_width).min(img_width - 1) as i32;
            let y = (ty % img_height).min(img_height - 1) as i32;
            
            get_pixel_color(image, x, y)
        } else {
            // Fallback for unknown characters
            Color::WHITE
        }
    }

    pub fn get_texture_dimensions(&self, ch: char, maze_type: MazeType) -> (u32, u32) {
        let images = match maze_type {
            MazeType::University => &self.university_images,
            MazeType::Starship => &self.starship_images,
        };
        
        if let Some(image) = images.get(&ch) {
            (image.width as u32, image.height as u32)
        } else {
            (64, 64) // Default fallback size
        }
    }

    pub fn get_texture(&self, ch: char, maze_type: MazeType) -> Option<&Texture2D> {
        let textures = match maze_type {
            MazeType::University => &self.university_textures,
            MazeType::Starship => &self.starship_textures,
        };
        textures.get(&ch)
    }

    // Compatibility method for the existing MazeType-based system
    pub fn get_texture_pixel(&self, maze_type: MazeType, x: i32, y: i32) -> Color {
        // Use a default character for backward compatibility
        let ch = '#'; // Default wall character
        
        if x < 0 || y < 0 {
            return Color::GRAY;
        }
        
        self.get_pixel_color(ch, x as u32, y as u32, maze_type)
    }
}

fn get_pixel_color(image: &Image, x: i32, y: i32) -> Color {
    let width = image.width as usize;
    let height = image.height as usize;

    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
        return Color::WHITE;
    }

    let x = x as usize;
    let y = y as usize;

    let data_len = width * height * 4;

    unsafe {
        // Check if data pointer is null
        if image.data.is_null() {
            return Color::WHITE;
        }

        let data = slice::from_raw_parts(image.data as *const u8, data_len);

        let idx = (y * width + x) * 4;

        if idx + 3 >= data_len {
            return Color::WHITE;
        }

        Color::new(data[idx], data[idx + 1], data[idx + 2], data[idx + 3])
    }
}
