// Bundle turf line-intersect and helpers into a single file
import lineIntersect from '@turf/line-intersect';
import { featureCollection, lineString, point } from '@turf/helpers';

// Export as a global turf object with the functions we need
export default {
  lineIntersect,
  featureCollection,
  lineString,
  point
};
