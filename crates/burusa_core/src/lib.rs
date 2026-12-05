//! Identidade compartilhada por todos os minigames.
#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    pub trait_name: &'static str,
    pub description: &'static str,
    pub color: [u8; 3],
}
pub const CAST: [Character; 6] = [
    Character { id: "riko", name: "Riko", trait_name: "Reservada", description: "Curiosa, sensível e inicialmente tímida. Observa antes de se manifestar.", color: [229,130,169] },
    Character { id: "yuna", name: "Yuna", trait_name: "Confiante", description: "Calma, segura e com iniciativa. Prefere conduzir conversas com tranquilidade.", color: [240,157,90] },
    Character { id: "akira", name: "Akira", trait_name: "Competitiva", description: "Ousada, direta e brincalhona. Gosta de desafios e de vencer.", color: [116,160,240] },
    Character { id: "hina", name: "Hina", trait_name: "Tímida", description: "Curiosa e cautelosa. Vai ganhando confiança conforme a partida avança.", color: [237,204,110] },
    Character { id: "reina", name: "Reina", trait_name: "Analítica (provisório)", description: "Observadora e lógica. Personalidade definitiva a confirmar com o Grok.", color: [157,190,124] },
    Character { id: "mei", name: "Mei", trait_name: "Sociável (provisório)", description: "Amigável e comunicativa. Personalidade definitiva a confirmar com o Grok.", color: [157,171,219] },
];
