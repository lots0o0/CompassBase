// Snake Game WASM Loader
// Loads the Rust WASM module and forwards keyboard events

(async function () {
    const canvas = document.getElementById('canvas');
    const loading = document.getElementById('loading');

    try {
        // Load WASM module
        // When using wasm-bindgen, the generated JS glue code handles instantiation
        // For macroquad-based games, we use the quad-bindgen approach
        //
        // Option 1: Using wasm-bindgen (requires adding wasm-bindgen dependency)
        // const wasm = await import('./pkg/snake_game.js');
        // await wasm.default();

        // Option 2: Using macroquad's built-in WASM support
        // Macroquad uses miniquad which has its own WASM loading mechanism
        // The generated HTML by macroquad is self-contained

        // For now, show instructions for building and serving
        loading.textContent = 'Build with: cargo build --target wasm32-unknown-unknown --release';
        loading.textContent += '\nThen use wasm-bindgen or macroquad\'s built-in WASM support';

        // Forward keyboard events to canvas (macroquad handles this internally)
        canvas.setAttribute('tabindex', '0');
        canvas.focus();

        canvas.addEventListener('click', () => canvas.focus());

        // Prevent default on arrow keys and space to avoid page scrolling
        document.addEventListener('keydown', (e) => {
            if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space'].includes(e.code)) {
                e.preventDefault();
            }
        });

        // Web Storage API for leaderboard persistence
        // Exposed to WASM via js_sys / web_sys
        window.snakeLeaderboard = {
            getScores: function () {
                try {
                    const data = localStorage.getItem('snake_leaderboard');
                    return data ? JSON.parse(data) : [];
                } catch {
                    return [];
                }
            },
            saveScore: function (score) {
                try {
                    const scores = this.getScores();
                    scores.push({ score: score, date: new Date().toISOString() });
                    scores.sort((a, b) => b.score - a.score);
                    scores.splice(10); // Keep top 10
                    localStorage.setItem('snake_leaderboard', JSON.stringify(scores));
                } catch {
                    // Storage full or unavailable — silently ignore
                }
            }
        };

    } catch (err) {
        loading.textContent = 'Failed to load WASM: ' + err.message;
        console.error(err);
    }
})();
