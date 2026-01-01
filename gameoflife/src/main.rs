use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Scale, Window, WindowOptions};

const WIDTH: usize = 20;
const HEIGHT: usize = 20;
const BUFFER_LEN: usize = WIDTH * HEIGHT;
const WINDOW_TITLE_PLAYING: &str = "Game of Life - [SPACE to pause] [ESC to exit] [C to clear]";
const WINDOW_TITLE_PAUSED: &str = "Game of Life - [SPACE to run] [ESC to exit] [C to clear]";
const ALIVE: u32 = 0xDAAB2D;
const DEAD: u32 = 0x262626;
const SURROUNDING_PIXEL_INDEXES: [i32; 8] = [
    (-(WIDTH as i32) - 1),
    -(WIDTH as i32),
    (-(WIDTH as i32) + 1),
    (-1),
    (1),
    ((WIDTH as i32) - 1),
    (WIDTH as i32),
    ((WIDTH as i32) + 1),
];

fn update_window_settings(window: &mut Window, simulation_running: &bool) {
    if *simulation_running {
        window.set_title(WINDOW_TITLE_PLAYING);
    } else {
        window.set_title(WINDOW_TITLE_PAUSED);
    }
}

fn render_to_terminal(buffers: &[Vec<u32>; 2], buffer_index: usize) {
    println!("\n-------------");
    for (px_idx, px) in buffers[buffer_index].iter().enumerate() {
        if *px == ALIVE {
            print!("X");
        } else {
            print!(".");
        }
        if px_idx % WIDTH == (WIDTH - 1) {
            print!("\n");
        }
    }
}

fn handle_user_input(
    window: &mut Window,
    run_simulation: &mut bool,
    last_mouse_down_position: &mut Option<(u32, u32)>,
    buffers: &mut [Vec<u32>; 2],
    buffer_index: &mut usize,
) {
    if window.is_key_down(Key::Escape) {
        panic!("exit :3");
    } else if window.get_mouse_down(MouseButton::Left) {
        let current_position = window
            .get_mouse_pos(MouseMode::Clamp)
            .map(|mouse| (mouse.0 as u32, mouse.1 as u32));

        // check the mouse is in bounds.
        if current_position == None {
            return;
        }

        // check that the mouse position is not the previous position.
        if let Some(cur_pos) = current_position {
            if let Some(lmdp) = last_mouse_down_position {
                if cur_pos.0 == lmdp.0 && cur_pos.1 == lmdp.1 {
                    return;
                }
            }
        }

        *last_mouse_down_position = current_position;

        // update the square
        if let Some(cur_pos) = current_position {
            let px_idx: usize = (cur_pos.0 + cur_pos.1 * WIDTH as u32) as usize;
            if buffers[*buffer_index][px_idx] == ALIVE {
                buffers[*buffer_index][px_idx] = DEAD;
            } else {
                buffers[*buffer_index][px_idx] = ALIVE;
            }
        }
    } else if !window.get_mouse_down(MouseButton::Left) {
        *last_mouse_down_position = None;
    }

    for key_pressed in window.get_keys_pressed(KeyRepeat::Yes).iter() {
        if key_pressed.eq(&Key::Space) {
            *run_simulation = !*run_simulation;
        } else if key_pressed.eq(&Key::C) {
            *buffers = [vec![DEAD; BUFFER_LEN], vec![DEAD; BUFFER_LEN]];
        } else if key_pressed.eq(&Key::S) {
            run_simulation_step(buffers, buffer_index);
        }
    }
}

fn run_simulation_step(buffers: &mut [Vec<u32>; 2], buffer_index: &mut usize) {
    for p_idx in 0..BUFFER_LEN {
        let mut alive_neighbor_count: i32 = 0;
        let cell_is_alive: bool = buffers[*buffer_index][p_idx as usize] == ALIVE;

        for pixel_buffer_index in SURROUNDING_PIXEL_INDEXES.iter() {
            let mut index: i32 = (p_idx as i32) + *pixel_buffer_index;
            if index < 0 {
                // handle bottom -> top
                index = BUFFER_LEN as i32 + index;
            } else if index >= BUFFER_LEN as i32 {
                // handle top -> bottom
                index = index - BUFFER_LEN as i32;
            }

            // check if the cell around it is alive.
            if buffers[*buffer_index][index as usize] == ALIVE {
                alive_neighbor_count += 1;
            }
        }

        // check cell alive / dead states
        if cell_is_alive && alive_neighbor_count < 2 {
            buffers[*buffer_index ^ 1][p_idx] = DEAD;
        } else if cell_is_alive && (alive_neighbor_count == 2 || alive_neighbor_count == 3) {
            buffers[*buffer_index ^ 1][p_idx] = ALIVE;
        } else if cell_is_alive && alive_neighbor_count > 3 {
            buffers[*buffer_index ^ 1][p_idx] = DEAD;
        } else if !cell_is_alive && alive_neighbor_count == 3 {
            buffers[*buffer_index ^ 1][p_idx] = ALIVE;
        } else {
            buffers[*buffer_index ^ 1][p_idx] = DEAD;
        }
    }
    *buffer_index ^= 1; // flip between 0 and 1 buffer
    // render_to_terminal(&buffers, *buffer_index);
}

// note: there is a wrap around bug here, might say its a feature cus i cba to fix it.
fn main() {
    let mut run_simulation: bool = true;
    let mut last_mouse_down_position: Option<(u32, u32)> = None;
    let mut buffers: [Vec<u32>; 2] = [vec![DEAD; BUFFER_LEN], vec![DEAD; BUFFER_LEN]];

    // basic glider demo
    let target_pixel: usize = (WIDTH * 2) + 1;
    buffers[0][target_pixel - WIDTH] = ALIVE;
    buffers[0][target_pixel + 1] = ALIVE;
    buffers[0][target_pixel + WIDTH - 1] = ALIVE;
    buffers[0][target_pixel + WIDTH] = ALIVE;
    buffers[0][target_pixel + WIDTH + 1] = ALIVE;

    buffers[0][WIDTH * 3 + 10] = ALIVE;
    buffers[0][WIDTH * 3 + 11] = ALIVE;
    buffers[0][WIDTH * 3 + 12] = ALIVE;

    let mut buffer_index: usize = 0;
    let window_options = WindowOptions {
        scale: Scale::X32,
        ..Default::default()
    };
    let mut window: Window =
        Window::new("...", WIDTH, HEIGHT, window_options).unwrap_or_else(|e| {
            panic!("{}", e);
        });
    update_window_settings(&mut window, &run_simulation);

    window
        .update_with_buffer(&buffers[0], WIDTH, HEIGHT)
        .unwrap();

    window.set_key_repeat_delay(0.5);
    window.set_target_fps(10);

    let mut noise;
    let mut carry;
    let mut seed = 0xbeefu32;

    while window.is_open() {
        handle_user_input(
            &mut window,
            &mut run_simulation,
            &mut last_mouse_down_position,
            &mut buffers,
            &mut buffer_index,
        );

        update_window_settings(&mut window, &run_simulation);
        if run_simulation {
            run_simulation_step(&mut buffers, &mut buffer_index);
        }

        for pixel in buffers[buffer_index].iter_mut() {
            if pixel == &ALIVE {
                continue;
            }
            noise = seed;
            noise >>= 3;
            noise ^= seed;
            carry = noise & 1;
            noise >>= 1;
            seed >>= 1;
            seed |= carry << 30;
            noise &= 0xFF;

            *pixel = (noise << 16) | (noise << 8) | noise;
        }

        window
            .update_with_buffer(&buffers[buffer_index], WIDTH, HEIGHT)
            .unwrap();

        // from Window::update_with_buffer:
        // "Also only one of update_with_buffer or update should be called for updating a single window."
        // ... however, without calling Window::update here, some elements on the screen refuse to visually update.
        window.update();
    }
}
