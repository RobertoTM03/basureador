import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { OBJLoader } from 'three/examples/jsm/loaders/OBJLoader.js';
import { STLLoader } from 'three/examples/jsm/loaders/STLLoader.js';
import { PLYLoader } from 'three/examples/jsm/loaders/PLYLoader.js';
import { FBXLoader } from 'three/examples/jsm/loaders/FBXLoader.js';

// mount(container, url, ext, resolve) -> Promise<{dispose}>
// resolve(nombreRelativo) devuelve la URL de un archivo hermano (texturas, .bin...).
async function mount(container, url, ext, resolve) {
  const w = () => container.clientWidth || 600, h = () => container.clientHeight || 400;
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  renderer.setSize(w(), h());
  renderer.setClearColor(0x1e1e1e);
  container.appendChild(renderer.domElement);
  renderer.domElement.style.cssText = 'width:100%;height:100%;display:block';

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(45, w() / h(), 0.01, 10000);
  scene.add(new THREE.HemisphereLight(0xffffff, 0x444455, 1.6));
  const dir = new THREE.DirectionalLight(0xffffff, 2.2);
  scene.add(dir, dir.target);
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;

  const manager = new THREE.LoadingManager();
  manager.setURLModifier(u => {
    if (u.startsWith('data:') || u.startsWith('blob:')) return u;
    try {
      const a = new URL(u, location.href);
      if (a.origin === location.origin && a.pathname !== '/file') {
        return resolve(decodeURIComponent(a.pathname.replace(/^\//, '')));
      }
    } catch {}
    return u;
  });

  const grey = () => new THREE.MeshStandardMaterial({ color: 0xb8b8c0, roughness: 0.6, metalness: 0.1 });
  let obj;
  if (ext === 'glb' || ext === 'gltf') {
    obj = (await new GLTFLoader(manager).loadAsync(url)).scene;
  } else if (ext === 'obj') {
    obj = await new OBJLoader(manager).loadAsync(url);
    obj.traverse(c => { if (c.isMesh) c.material = grey(); });
  } else if (ext === 'fbx') {
    obj = await new FBXLoader(manager).loadAsync(url);
  } else if (ext === 'stl' || ext === 'ply') {
    const g = await (ext === 'stl' ? new STLLoader(manager) : new PLYLoader(manager)).loadAsync(url);
    g.computeVertexNormals();
    const mat = g.hasAttribute('color')
      ? new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.6 }) : grey();
    obj = new THREE.Mesh(g, mat);
  } else throw new Error('Formato 3D no soportado');
  scene.add(obj);

  // Encuadre automatico
  const box = new THREE.Box3().setFromObject(obj);
  const size = box.getSize(new THREE.Vector3()), center = box.getCenter(new THREE.Vector3());
  const r = Math.max(size.x, size.y, size.z) || 1;
  const grid = new THREE.GridHelper(r * 3, 20, 0x555555, 0x333333);
  grid.position.set(center.x, box.min.y, center.z);
  scene.add(grid);
  camera.near = r / 1000; camera.far = r * 100; camera.updateProjectionMatrix();
  camera.position.copy(center).add(new THREE.Vector3(1, 0.7, 1.2).normalize().multiplyScalar(r * 1.9));
  controls.target.copy(center); controls.update();

  let raf, alive = true;
  const tick = () => {
    if (!alive) return;
    dir.position.copy(camera.position); dir.target.position.copy(controls.target);
    controls.update(); renderer.render(scene, camera);
    raf = requestAnimationFrame(tick);
  };
  tick();
  const ro = new ResizeObserver(() => {
    renderer.setSize(w(), h()); camera.aspect = w() / h(); camera.updateProjectionMatrix();
  });
  ro.observe(container);

  return {
    dispose() {
      alive = false; cancelAnimationFrame(raf); ro.disconnect(); controls.dispose();
      scene.traverse(o => {
        o.geometry?.dispose();
        [].concat(o.material || []).forEach(m => { for (const k in m) m[k]?.isTexture && m[k].dispose(); m.dispose(); });
      });
      renderer.dispose(); renderer.domElement.remove();
    },
  };
}
window.Viewer3D = { mount };
