mod engine;

use engine::Engine;

fn main() {
    let mut engine = Engine::new();

    println!("==============================");
    println!(" RUST ANDROID NATIVE ENGINE");
    println!(" Version: 0.1.0");
    println!("==============================");

    engine.initialize();
    engine.update(0.016);
    engine.handle_touch(120.0, 240.0);
    engine.render();
    engine.shutdown();
}
