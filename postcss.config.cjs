module.exports = {
  plugins: [
    require('postcss-import'),
    require('postcss-nesting'),
    require('postcss-preset-env')({
      stage: 3,
      features: {
        'nesting-rules': true
      },
      autoprefixer: { grid: true }
    })
  ]
};
