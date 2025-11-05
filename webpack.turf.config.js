const path = require('path');

module.exports = {
  mode: 'production',
  entry: './src-js/turf-bundle.js',
  output: {
    filename: 'turf-line-intersect.js',
    path: path.resolve(__dirname, 'assets'),
    library: {
      name: 'turf',
      type: 'var',
      export: 'default'
    }
  },
  optimization: {
    minimize: true
  }
};
