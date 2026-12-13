mod data_types;
mod functions;
mod guess_game;
mod ownership;

use data_types::*;
use functions::*;
use guess_game::*;
use ownership::*;

fn main() {
    guess_game();
    data_types();
    expressions();
    ownership();
}
