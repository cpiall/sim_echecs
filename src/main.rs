mod pieces;
use pieces::correspondance;
use pieces::{Couleur, Sortepiece, Piece};

mod plateau;
use plateau::Plateau;
use plateau::{affichage};


fn main() {
    affichage(&Plateau::nouveau());
}
