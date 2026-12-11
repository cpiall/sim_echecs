pub enum Sortepiece {
    Roi, 
    Dame, 
    Tour, 
    Cavalier, 
    Fou, 
    Pion, 
    None
}

pub enum Couleur {
    Blanc, 
    Noir, 
    None
}

pub struct Piece {
    couleur : Couleur,
    sorte : Sortepiece 
}

pub fn correspondance (piece : Piece) -> &'static str {
    match piece {
        Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Roi} => "RB", 
        Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Dame} => "DB", 
        Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Tour} => "TB", 
        Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Cavalier} => "CB", 
        Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Fou} => "FB", 
        Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Pion} => "PB", 
        Piece {couleur : Couleur::Noir, sorte : Sortepiece::Roi} => "RN", 
        Piece {couleur : Couleur::Noir, sorte : Sortepiece::Dame} => "DN", 
        Piece {couleur : Couleur::Noir, sorte : Sortepiece::Tour} => "TN", 
        Piece {couleur : Couleur::Noir, sorte : Sortepiece::Cavalier} => "CN", 
        Piece {couleur : Couleur::Noir, sorte : Sortepiece::Fou} => "FN", 
        Piece {couleur : Couleur::Noir, sorte : Sortepiece::Pion} => "PB", 
        Piece {couleur , sorte } => "  "
    }
}