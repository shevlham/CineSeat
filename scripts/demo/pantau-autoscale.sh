#!/usr/bin/env bash
# Pemantau live autoscale CineSeat untuk Azure Cloud Shell (Bash).
# Menampilkan, diperbarui tiap INTERVAL detik:
#   - jumlah VM (kapasitas VM Scale Set) dan status tiap VM
#   - CPU rata-rata 5 menit semua VM (angka yang dipakai aturan autoscale)
#   - CPU per VM (1 menit terakhir)
#   - riwayat kejadian autoscale (scale out / scale in)
# Pemakaian:  bash pantau-autoscale.sh        (default tiap 20 detik)
#             bash pantau-autoscale.sh 10     (tiap 10 detik)
# Berhenti: Ctrl+C

RG=CineSeat
VMSS=cineseat-api
INTERVAL=${1:-20}
SUB=$(az account show --query id -o tsv)
ID=/subscriptions/$SUB/resourceGroups/$RG/providers/Microsoft.Compute/virtualMachineScaleSets/$VMSS
AWAL=$(az vmss show -g $RG -n $VMSS --query sku.capacity -o tsv)

while true; do
  JAM=$(TZ=Asia/Jakarta date +%H:%M:%S)
  CAP=$(az vmss show -g $RG -n $VMSS --query sku.capacity -o tsv)
  VMS=$(az vmss list-instances -g $RG -n $VMSS --expand instanceView \
    --query "[].{VM:osProfile.computerName, Status:instanceView.statuses[1].displayStatus, Provisioning:provisioningState}" -o table)
  AVG5=$(az monitor metrics list --resource "$ID" --metric "Percentage CPU" --interval PT5M --offset 15m \
    --aggregation Average --query "value[0].timeseries[0].data[?average!=null] | [-1].average" -o tsv 2>/dev/null)
  CPUVM=$(az monitor metrics list --resource "$ID" --metric "Percentage CPU" --interval PT1M --offset 8m \
    --aggregation Average --filter "VMName eq '*'" \
    --query "value[0].timeseries[].{VM:metadatavalues[0].value, CPU_persen:data[?average!=null] | [-1].average}" -o table 2>/dev/null)
  EVT=$(az monitor activity-log list --resource-group $RG --offset 2h \
    --query "[?contains(operationName.value,'utoscale')].{Waktu_UTC:eventTimestamp, Kejadian:operationName.localizedValue, Status:status.value}" \
    -o table 2>/dev/null | head -8)

  clear
  echo "=============== PANTAU AUTOSCALE CINESEAT · $JAM WIB ==============="
  if [ "$CAP" -gt "$AWAL" ] 2>/dev/null; then
    echo ">>> SCALE OUT TERJADI: $AWAL VM  ->  $CAP VM <<<"
  else
    echo "Jumlah VM: $CAP"
  fi
  echo "Aturan: CPU rata-rata > 70% selama 5 menit -> +1 VM  (min 2, maks 3)"
  printf "CPU rata-rata semua VM (5 menit, dipakai autoscale): %s%%\n" "${AVG5:-belum ada data}"
  echo
  echo "--- Status VM ---"
  echo "$VMS"
  echo
  echo "--- CPU per VM, 1 menit terakhir (metrik Azure terlambat ±1-3 menit) ---"
  echo "${CPUVM:-belum ada data}"
  echo
  echo "--- Riwayat autoscale (2 jam terakhir) ---"
  echo "${EVT:-belum ada kejadian}"
  echo
  echo "(diperbarui tiap $INTERVAL detik · Ctrl+C untuk berhenti)"
  sleep "$INTERVAL"
done
