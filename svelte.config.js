import preprocess from 'svelte-preprocess';
import adapter from '@sveltejs/adapter-auto';

const dev = process.env.NODE_ENV !== 'production';

const config = {
  compilerOptions: {
    dev,
    preserveWhitespace: true
  },

  preprocess: preprocess({
    sourceMap: dev,
    typescript: true,
    postcss: true,
    scss: {
      includePaths: ['src', 'node_modules']
    }
  }),

  kit: {
    adapter: adapter()
  }
};

export default config;
