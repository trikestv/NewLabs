//! Le moteur de NewLabs hors du navigateur. `coeur` : le pont, identique à `core.js`. `flux` : entrée recalée sur l'horloge de la sortie. `proto` : messages échangés avec la page. `moteur` : fils audio. `maj` : mises à jour de l'application. `separe` : séparation des pistes sur tous les cœurs. `son` : carte son sous Windows.
pub mod coeur; pub mod flux; pub mod moteur; pub mod maj; pub mod proto; pub mod separe; pub mod vst;
#[cfg(windows)] pub mod son;
#[cfg(windows)] pub mod fenetre;
