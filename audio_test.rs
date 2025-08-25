// Test raylib audio capabilities
use raylib::prelude::*;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(400, 300)
        .title("Audio Test")
        .build();

    // Try to initialize audio
    let audio_result = RaylibAudio::init_audio_device();
    match audio_result {
        Ok(mut audio) => {
            println!("Audio device initialized successfully!");
            
            // Try to load music
            let music_path = "assets/audio/background_music.wav";
            if let Ok(mut music) = Music::load_music_stream(&thread, music_path) {
                println!("Music loaded successfully!");
                music.play();
                
                while !rl.window_should_close() {
                    music.update();
                    let mut d = rl.begin_drawing(&thread);
                    d.clear_background(Color::BLACK);
                    d.draw_text("Audio Test - Music Playing", 10, 10, 20, Color::WHITE);
                }
            } else {
                println!("Failed to load music");
            }
        }
        Err(e) => {
            println!("Failed to initialize audio: {:?}", e);
        }
    }
}
