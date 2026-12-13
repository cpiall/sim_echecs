mod pieces;
use pieces::correspondance;
use pieces::{Couleur, SortePiece, Piece};

mod plateau;
use plateau::Plateau;
use plateau::{affichage};

mod mouvement; 
use mouvement::nombre_etats_possibles;

fn main() {
    affichage(&Plateau::nouveau());
    let mut plat = Plateau::nouveau();
    let n = nombre_etats_possibles(2, &mut plat);
    println!("{n}")
}
