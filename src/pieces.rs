#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortePiece {
    Roi,
    Dame,
    Tour,
    Cavalier,
    Fou,
    Pion,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Couleur {
    Blanc,
    Noir,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub couleur: Couleur,
    pub sorte: SortePiece,
}

pub fn correspondance(piece: Option<Piece>) -> &'static str {
    match piece {
        Some(Piece {
            couleur: Couleur::Blanc,
            sorte: SortePiece::Roi,
        }) => "RB",
        Some(Piece {
            couleur: Couleur::Blanc,
            sorte: SortePiece::Dame,
        }) => "DB",
        Some(Piece {
            couleur: Couleur::Blanc,
            sorte: SortePiece::Tour,
        }) => "TB",
        Some(Piece {
            couleur: Couleur::Blanc,
            sorte: SortePiece::Cavalier,
        }) => "CB",
        Some(Piece {
            couleur: Couleur::Blanc,
            sorte: SortePiece::Fou,
        }) => "FB",
        Some(Piece {
            couleur: Couleur::Blanc,
            sorte: SortePiece::Pion,
        }) => "PB",
        Some(Piece {
            couleur: Couleur::Noir,
            sorte: SortePiece::Roi,
        }) => "RN",
        Some(Piece {
            couleur: Couleur::Noir,
            sorte: SortePiece::Dame,
        }) => "DN",
        Some(Piece {
            couleur: Couleur::Noir,
            sorte: SortePiece::Tour,
        }) => "TN",
        Some(Piece {
            couleur: Couleur::Noir,
            sorte: SortePiece::Cavalier,
        }) => "CN",
        Some(Piece {
            couleur: Couleur::Noir,
            sorte: SortePiece::Fou,
        }) => "FN",
        Some(Piece {
            couleur: Couleur::Noir,
            sorte: SortePiece::Pion,
        }) => "PN",
        None => "  ",
    }
}
