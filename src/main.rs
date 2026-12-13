#[path = "001_guess_game.rs"]
mod guess_game;

#[path = "002_data_types.rs"]
mod data_types;

#[path = "003_functions.rs"]
mod functions;

#[path = "004_ownership.rs"]
mod ownership;

#[path = "005_references.rs"]
mod references;

use data_types::*;
use functions::*;
use guess_game::*;
use ownership::*;
use references::*;

fn main() {
    guess_game();
    data_types();
    expressions();
    ownership();
    references();
}
