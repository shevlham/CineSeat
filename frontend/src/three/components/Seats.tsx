import { useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import type { ThreeEvent } from '@react-three/fiber';
import * as THREE from 'three';
import { mergeGeometries } from 'three/examples/jsm/utils/BufferGeometryUtils.js';
import type { SeatStatus, ShowtimeSeat } from '@/types/auditorium';

export const SEAT_COLORS: Record<SeatStatus | 'SELECTED', string> = {
  AVAILABLE: '#22c55e',
  SELECTED: '#3b82f6',
  RESERVED: '#f59e0b',
  OCCUPIED: '#ef4444',
  UNAVAILABLE: '#4b5563',
};

/**
 * Geometri kursi bioskop (dudukan, sandaran, dua sandaran tangan) digabung menjadi satu
 * BufferGeometry. Model menghadap +z lokal, alas di y = 0.
 */
function createChairGeometry(scale: number): THREE.BufferGeometry {
  const parts: THREE.BufferGeometry[] = [];
  const add = (w: number, h: number, d: number, x: number, y: number, z: number) => {
    const g = new THREE.BoxGeometry(w, h, d);
    g.translate(x, y, z);
    parts.push(g);
  };
  add(0.56, 0.14, 0.5, 0, 0.42, 0.02); // dudukan
  add(0.56, 0.62, 0.1, 0, 0.76, -0.24); // sandaran (di belakang, menjauhi layar)
  add(0.06, 0.3, 0.5, -0.31, 0.5, 0); // sandaran tangan kiri
  add(0.06, 0.3, 0.5, 0.31, 0.5, 0); // sandaran tangan kanan
  add(0.5, 0.35, 0.36, 0, 0.17, -0.04); // kaki/rangka
  const merged = mergeGeometries(parts, false);
  parts.forEach((p) => p.dispose());
  merged.scale(scale, scale, scale);
  return merged;
}

interface SeatsProps {
  seats: readonly ShowtimeSeat[];
  selected: ReadonlySet<number>;
  hoveredId: number | null;
  focusedId: number | null;
  /** Lebar antar-kursi dari layout; dipakai untuk menskalakan model. */
  spacing: number;
  interactive: boolean;
  onHover: (seat: ShowtimeSeat | null) => void;
  onPick: (seat: ShowtimeSeat) => void;
}

/**
 * Semua kursi dalam SATU InstancedMesh (satu draw call). Indeks instance = indeks kursi di
 * array dari API, sehingga setiap kursi 3D terpetakan ke baris `seats` di database.
 */
export function Seats({ seats, selected, hoveredId, focusedId, spacing, interactive, onHover, onPick }: SeatsProps) {
  const mesh = useRef<THREE.InstancedMesh>(null);
  const geometry = useMemo(() => createChairGeometry(Math.min(1.1, spacing / 1.05)), [spacing]);
  const material = useMemo(() => new THREE.MeshStandardMaterial({ roughness: 0.7, metalness: 0.05 }), []);
  const color = useMemo(() => new THREE.Color(), []);

  useEffect(
    () => () => {
      geometry.dispose();
    },
    [geometry],
  );
  useEffect(() => () => material.dispose(), [material]);

  // Posisi/rotasi hanya berubah saat daftar kursi berubah.
  useLayoutEffect(() => {
    const m = mesh.current;
    if (!m) return;
    const dummy = new THREE.Object3D();
    seats.forEach((s, i) => {
      dummy.position.set(s.position.x, s.position.y, s.position.z);
      dummy.rotation.set(0, s.rotationY, 0);
      dummy.updateMatrix();
      m.setMatrixAt(i, dummy.matrix);
    });
    m.instanceMatrix.needsUpdate = true;
    m.computeBoundingSphere();
    m.computeBoundingBox();
  }, [seats]);

  // Warna diperbarui secara imperatif: tidak ada re-render React per kursi.
  useLayoutEffect(() => {
    const m = mesh.current;
    if (!m) return;
    seats.forEach((s, i) => {
      const state = selected.has(s.id) ? 'SELECTED' : s.status;
      color.set(SEAT_COLORS[state]);
      if (s.id === hoveredId && s.status === 'AVAILABLE') color.offsetHSL(0, 0, 0.15);
      if (s.id === focusedId) color.offsetHSL(0, 0, 0.08);
      m.setColorAt(i, color);
    });
    if (m.instanceColor) m.instanceColor.needsUpdate = true;
  }, [seats, selected, hoveredId, focusedId, color]);

  const seatAt = (e: ThreeEvent<PointerEvent | MouseEvent>) =>
    e.instanceId === undefined ? null : (seats[e.instanceId] ?? null);

  return (
    <instancedMesh
      key={seats.length}
      ref={mesh}
      args={[geometry, material, seats.length]}
      onPointerMove={(e) => {
        e.stopPropagation();
        onHover(seatAt(e));
      }}
      onPointerOut={() => onHover(null)}
      onClick={(e) => {
        if (!interactive) return;
        e.stopPropagation();
        const seat = seatAt(e);
        if (seat) onPick(seat);
      }}
    />
  );
}
