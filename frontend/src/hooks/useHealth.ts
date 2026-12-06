import { useQuery } from '@tanstack/react-query';
import { get } from '@/services/api';
import type { Health } from '@/types/api';

export function useHealth() {
  return useQuery({
    queryKey: ['health'],
    queryFn: ({ signal }) => get<Health>('/health', signal),
    refetchInterval: 15_000,
    retry: false,
  });
}
