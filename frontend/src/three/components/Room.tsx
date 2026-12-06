import { useEffect, useMemo } from 'react';
import * as THREE from 'three';
import type { Box, RoomGeometry } from '../generators/roomGeometry';

function BoxMesh({ box, color, roughness = 0.9 }: { box: Box; color: string; roughness?: number }) {
  return (
    <mesh position={[box.center.x, box.center.y, box.center.z]}>
      <boxGeometry args={[box.size.x, box.size.y, box.size.z]} />
      <meshStandardMaterial color={color} roughness={roughness} />
    </mesh>
  );
}

/** Layar sedikit melengkung untuk layar lebar: bidang dengan verteks yang ditekuk ke arah penonton. */
function Screen({ room }: { room: RoomGeometry }) {
  const { center, width, height, curved } = room.screen;
  const geometry = useMemo(() => {
    const g = new THREE.PlaneGeometry(width, height, curved ? 32 : 1, 1);
    if (curved) {
      const pos = g.attributes.position as THREE.BufferAttribute;
      for (let i = 0; i < pos.count; i++) {
        const u = pos.getX(i) / (width / 2);
        pos.setZ(i, u * u * 0.6);
      }
      pos.needsUpdate = true;
      g.computeVertexNormals();
    }
    return g;
  }, [width, height, curved]);
  useEffect(() => () => geometry.dispose(), [geometry]);

  return (
    <group position={[center.x, center.y, center.z]}>
      {/* Bingkai hitam di belakang layar */}
      <mesh position={[0, 0, -0.05]}>
        <planeGeometry args={[width + 0.6, height + 0.6]} />
        <meshStandardMaterial color="#050505" />
      </mesh>
      <mesh geometry={geometry}>
        <meshBasicMaterial color="#dbe4ff" toneMapped={false} side={THREE.DoubleSide} />
      </mesh>
      {/* Cahaya yang dipancarkan layar ke arah penonton */}
      <pointLight position={[0, 0, 3]} intensity={18} distance={45} decay={1.2} color="#c7d2fe" />
    </group>
  );
}

/** Ruangan auditorium prosedural: lantai, undakan, panggung, dinding, plafon, layar, lampu. */
export function Room({ room }: { room: RoomGeometry }) {
  const { minX, maxX, frontZ, backZ, height } = room.bounds;
  const width = maxX - minX;
  const depth = backZ - frontZ;
  const cx = (minX + maxX) / 2;
  const cz = (frontZ + backZ) / 2;

  // Lampu dinding kecil di kedua sisi, setiap ±4 m.
  const sconces = useMemo(() => {
    const out: [number, number][] = [];
    for (let z = frontZ + 4; z < backZ - 1; z += 4) {
      out.push([minX + 0.06, z], [maxX - 0.06, z]);
    }
    return out;
  }, [minX, maxX, frontZ, backZ]);

  return (
    <group>
      <ambientLight intensity={0.6} />
      <hemisphereLight args={['#c7c7ff', '#1a0f0a', 0.6]} />

      <BoxMesh box={room.floor} color="#4a2530" />
      {room.risers.map((r, i) => (
        <BoxMesh key={i} box={r} color={i % 2 ? '#3a1d24' : '#552a35'} />
      ))}
      <BoxMesh box={room.stage} color="#1a1a1a" roughness={0.6} />

      {/* Dinding kiri, kanan, belakang, depan, dan plafon */}
      <mesh position={[minX, height / 2, cz]} rotation={[0, Math.PI / 2, 0]}>
        <planeGeometry args={[depth, height]} />
        <meshStandardMaterial color="#1c1416" roughness={1} />
      </mesh>
      <mesh position={[maxX, height / 2, cz]} rotation={[0, -Math.PI / 2, 0]}>
        <planeGeometry args={[depth, height]} />
        <meshStandardMaterial color="#1c1416" roughness={1} />
      </mesh>
      <mesh position={[cx, height / 2, backZ]} rotation={[0, Math.PI, 0]}>
        <planeGeometry args={[width, height]} />
        <meshStandardMaterial color="#161012" roughness={1} />
      </mesh>
      <mesh position={[cx, height / 2, frontZ]}>
        <planeGeometry args={[width, height]} />
        <meshStandardMaterial color="#0d0d0d" roughness={1} />
      </mesh>
      <mesh position={[cx, height, cz]} rotation={[Math.PI / 2, 0, 0]}>
        <planeGeometry args={[width, depth]} />
        <meshStandardMaterial color="#0b0b0d" roughness={1} side={THREE.DoubleSide} />
      </mesh>

      {sconces.map(([x, z], i) => (
        <mesh key={i} position={[x, height * 0.55, z]}>
          <boxGeometry args={[0.08, 0.35, 0.2]} />
          <meshBasicMaterial color="#ffb366" toneMapped={false} />
        </mesh>
      ))}

      <Screen room={room} />
    </group>
  );
}
