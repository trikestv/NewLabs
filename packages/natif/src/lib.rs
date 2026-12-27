//! Le moteur de NewLabs hors du navigateur. `coeur` : le pont, identique à `core.js`. `flux` : entrée recalée sur l'horloge de la sortie. `proto` : messages échangés avec la page. `moteur` : fils audio. `wasapi` : carte son sous Windows.
pub mod coeur; pub mod flux; pub mod moteur; pub mod proto; pub mod vst;
#[cfg(windows)] pub mod son;
#[cfg(windows)] pub mod fenetre;
