pub enum Sortepiece {
    Roi, 
    Dame, 
    Tour, 
    Cavalier, 
    Fou, 
    Pion
}

pub enum Couleur {
    Blanc, 
    Noir
}

pub enum Piece {
    Present {couleur : Couleur, sorte : Sortepiece}, 
    None
}

pub fn correspondance (piece : Piece) -> &'static str {
    match piece {
        Piece::Present {couleur : Couleur::Blanc, sorte : Sortepiece::Roi} => "RB", 
        Piece::Present {couleur : Couleur::Blanc, sorte : Sortepiece::Dame} => "DB", 
        Piece::Present {couleur : Couleur::Blanc, sorte : Sortepiece::Tour} => "TB", 
        Piece::Present {couleur : Couleur::Blanc, sorte : Sortepiece::Cavalier} => "CB", 
        Piece::Present {couleur : Couleur::Blanc, sorte : Sortepiece::Fou} => "FB", 
        Piece::Present {couleur : Couleur::Blanc, sorte : Sortepiece::Pion} => "PB", 
        Piece::Present {couleur : Couleur::Noir, sorte : Sortepiece::Roi} => "RN", 
        Piece::Present {couleur : Couleur::Noir, sorte : Sortepiece::Dame} => "DN", 
        Piece::Present {couleur : Couleur::Noir, sorte : Sortepiece::Tour} => "TN", 
        Piece::Present {couleur : Couleur::Noir, sorte : Sortepiece::Cavalier} => "CN", 
        Piece::Present {couleur : Couleur::Noir, sorte : Sortepiece::Fou} => "FN", 
        Piece::Present {couleur : Couleur::Noir, sorte : Sortepiece::Pion} => "PB", 
        Piece::None => "  "
    }
}