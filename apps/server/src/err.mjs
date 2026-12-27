/** Erreur prévue : son message est fait pour être lu par la personne, et son code est celui de la réponse HTTP. */
export class Err extends Error { constructor(code, msg) { super(msg); this.code = code; } }
