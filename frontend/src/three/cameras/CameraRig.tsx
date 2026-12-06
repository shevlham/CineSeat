import { useEffect, useMemo, useRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import { OrbitControls } from '@react-three/drei';
import * as THREE from 'three';
import type { OrbitControls as OrbitControlsImpl } from 'three-stdlib';
import type { Vec3 } from '@/types/auditorium';

export interface CameraPose {
  position: Vec3;
  target: Vec3;
}

/** Jarak titik pusat orbit di depan mata saat mode POV (orbit kecil = melihat sekeliling). */
const POV_PIVOT = 0.05;
const YAW_LIMIT = THREE.MathUtils.degToRad(60);
const PITCH_LIMIT = THREE.MathUtils.degToRad(30);

const toV = (v: Vec3) => new THREE.Vector3(v.x, v.y, v.z);

/**
 * Mengatur kamera: ikhtisar (orbit/zoom/pan bebas) atau POV kursi. Perpindahan antar-pose
 * dianimasikan dengan interpolasi teredam; setelah tiba di kursi, kontrol dibatasi menjadi
 * "lihat sekeliling" (yaw ±60°, pitch ±30°) dari posisi mata.
 */
export function CameraRig({ overview, pov }: { overview: CameraPose; pov: CameraPose | null }) {
  const controls = useRef<OrbitControlsImpl>(null);
  const { camera } = useThree();
  const animating = useRef(true);

  const goal = useMemo(() => {
    if (!pov) return { position: toV(overview.position), target: toV(overview.target) };
    const eye = toV(pov.position);
    const forward = toV(pov.target).sub(eye).normalize();
    // Kamera di mata, pusat orbit sedikit di depannya ke arah layar.
    return { position: eye, target: eye.clone().addScaledVector(forward, POV_PIVOT) };
  }, [overview, pov]);

  useEffect(() => {
    animating.current = true;
    const c = controls.current;
    if (!c) return;
    c.enabled = false;
    c.minDistance = 0;
    c.maxDistance = Infinity;
    c.minAzimuthAngle = -Infinity;
    c.maxAzimuthAngle = Infinity;
    c.minPolarAngle = 0;
    c.maxPolarAngle = Math.PI;
  }, [goal]);

  useFrame((_, dt) => {
    const c = controls.current;
    if (!c || !animating.current) return;
    const k = 1 - Math.exp(-dt * 4.5);
    camera.position.lerp(goal.position, k);
    c.target.lerp(goal.target, k);
    c.update();
    if (camera.position.distanceTo(goal.position) < 0.01 && c.target.distanceTo(goal.target) < 0.01) {
      camera.position.copy(goal.position);
      c.target.copy(goal.target);
      animating.current = false;
      settle(c, pov !== null);
    }
  });

  return <OrbitControls ref={controls} makeDefault enableDamping dampingFactor={0.08} />;
}

function settle(c: OrbitControlsImpl, pov: boolean) {
  c.enabled = true;
  if (pov) {
    // Sudut dasar dari arah kamera → pusat orbit saat ini (menghadap layar).
    const offset = c.object.position.clone().sub(c.target);
    const spherical = new THREE.Spherical().setFromVector3(offset);
    c.minDistance = POV_PIVOT * 0.99;
    c.maxDistance = POV_PIVOT * 1.01;
    c.minAzimuthAngle = spherical.theta - YAW_LIMIT;
    c.maxAzimuthAngle = spherical.theta + YAW_LIMIT;
    c.minPolarAngle = Math.max(0.05, spherical.phi - PITCH_LIMIT);
    c.maxPolarAngle = Math.min(Math.PI - 0.05, spherical.phi + PITCH_LIMIT);
    c.enablePan = false;
    c.enableZoom = false;
    c.rotateSpeed = -0.35; // seret ke kanan = melihat ke kanan
  } else {
    c.minDistance = 3;
    c.maxDistance = 70;
    c.minPolarAngle = 0.1;
    c.maxPolarAngle = Math.PI / 2 - 0.02;
    c.enablePan = true;
    c.enableZoom = true;
    c.rotateSpeed = 0.6;
  }
  c.update();
}
