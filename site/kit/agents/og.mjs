/** `/demos/moves/` uses the picture `demos-moves`, and `/` uses `home`. */
export const ogName = (path) => path.split('/').filter(Boolean).join('-') || 'home';
