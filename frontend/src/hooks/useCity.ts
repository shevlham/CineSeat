import { useSyncExternalStore } from 'react';

/** Kota pilihan pengguna (string kosong = semua kota), disimpan per browser. */
const KEY = 'cineseat.city';
const listeners = new Set<() => void>();

function read(): string {
  try {
    return localStorage.getItem(KEY) ?? '';
  } catch {
    return '';
  }
}

let current = read();

export function setCity(city: string): void {
  current = city;
  try {
    if (city) localStorage.setItem(KEY, city);
    else localStorage.removeItem(KEY);
  } catch {
    // Abaikan: pilihan tetap berlaku di tab ini.
  }
  listeners.forEach((l) => l());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useCity(): [string, (city: string) => void] {
  const city = useSyncExternalStore(subscribe, () => current, () => '');
  return [city, setCity];
}
