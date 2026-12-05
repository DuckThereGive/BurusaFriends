//! Regras independentes da interface. Nesta versão, apenas preparação da partida.
use rand::seq::SliceRandom;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Assassina, Anjo, Detetive, Cidada }
impl Role {
    pub fn label(self) -> &'static str { match self { Self::Assassina => "Assassina", Self::Anjo => "Anjo", Self::Detetive => "Detetive", Self::Cidada => "Cidadã" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Spectator, Player }
pub struct MatchSetup { roles: [Role; 6], pub mode: Mode, pub controlled: usize }
impl MatchSetup {
    pub fn new(mode: Mode, controlled: usize) -> Self {
        let mut roles = [Role::Assassina, Role::Anjo, Role::Detetive, Role::Cidada, Role::Cidada, Role::Cidada];
        roles.shuffle(&mut rand::thread_rng());
        Self { roles, mode, controlled: controlled.min(5) }
    }
    pub fn visible_role(&self, i: usize, reveal: bool) -> Option<Role> {
        if (self.mode == Mode::Spectator && reveal) || (self.mode == Mode::Player && i == self.controlled) { self.roles.get(i).copied() } else { None }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn distribution() { for _ in 0..100 { let m=MatchSetup::new(Mode::Spectator,0); for (role,n) in [(Role::Assassina,1),(Role::Anjo,1),(Role::Detetive,1),(Role::Cidada,3)] { assert_eq!(m.roles.iter().filter(|&&r|r==role).count(),n); } } }
    #[test] fn player_privacy() { let m=MatchSetup::new(Mode::Player,2); for i in 0..6 { assert_eq!(m.visible_role(i,true).is_some(),i==2); } }
    #[test] fn spectator_privacy() { let m=MatchSetup::new(Mode::Spectator,0); assert!(m.visible_role(0,false).is_none()); assert!(m.visible_role(0,true).is_some()); }
}
