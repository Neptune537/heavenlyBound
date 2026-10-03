import * as THREE from 'three';

export const GLOBE_RADIUS = 100;
export const ATMOSPHERE_RADIUS = 103;

/**
 * Converts 2D world coordinates (0..1600, 0..1000) into 3D coordinates on the sphere
 */
export function worldXYToSphere(x: number, y: number, radius: number = GLOBE_RADIUS): THREE.Vector3 {
  const theta = (x / 1600) * Math.PI * 2 - Math.PI; // Longitude [-PI, PI]
  const phi = ((y / 1000) - 0.5) * (Math.PI * 0.84); // Latitude [-0.42*PI, 0.42*PI]
  
  const vx = radius * Math.cos(phi) * Math.sin(theta);
  const vy = -radius * Math.sin(phi); // Invert y so top of map is northern hemisphere
  const vz = radius * Math.cos(phi) * Math.cos(theta);
  
  return new THREE.Vector3(vx, vy, vz);
}

/**
 * Converts a 3D point on the sphere back to 2D world coordinates (0..1600, 0..1000)
 */
export function sphereToWorldXY(point: THREE.Vector3): { x: number; y: number } {
  const norm = point.clone().normalize();
  const phi = -Math.asin(Math.max(-1, Math.min(1, norm.y)));
  const theta = Math.atan2(norm.x, norm.z);
  
  let x = ((theta + Math.PI) / (Math.PI * 2)) * 1600;
  let y = (phi / (Math.PI * 0.84) + 0.5) * 1000;
  
  x = Math.max(10, Math.min(1590, x));
  y = Math.max(10, Math.min(990, y));
  
  return { x, y };
}

/**
 * Orient a 3D object on the sphere surface so its +Y axis points normal to the globe,
 * and its forward vector aligns with a given heading
 */
export function orientOnSphere(
  object: THREE.Object3D,
  positionOnSphere: THREE.Vector3,
  heading: number
) {
  object.position.copy(positionOnSphere);
  
  const normal = positionOnSphere.clone().normalize();
  const up = new THREE.Vector3(0, 1, 0);
  
  // Tangent vector
  let tangent = new THREE.Vector3().crossVectors(up, normal).normalize();
  if (tangent.lengthSq() < 0.001) {
    tangent = new THREE.Vector3(1, 0, 0);
  }
  const bitangent = new THREE.Vector3().crossVectors(normal, tangent).normalize();
  
  // Rotate tangent & bitangent by heading
  const forward = tangent.clone().multiplyScalar(Math.cos(heading)).add(bitangent.clone().multiplyScalar(Math.sin(heading)));
  
  const target = positionOnSphere.clone().add(forward);
  object.up.copy(normal);
  object.lookAt(target);
}
