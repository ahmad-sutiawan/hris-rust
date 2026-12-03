import React, { useEffect, useState } from 'react';
import { Edit2, ExternalLink, LocateFixed, MapPin, Plus, X } from 'lucide-react';
import { apiFetch } from '../lib/api';

interface Office {
  id: string;
  name: string;
  address: string;
  latitude: number;
  longitude: number;
  radius_meters: number;
  is_active: boolean;
}

export function OfficesPage({ isHrAdmin }: { isHrAdmin: boolean }) {
  const [offices, setOffices] = useState<Office[]>([]);
  const [showModal, setShowModal] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [locating, setLocating] = useState(false);
  const [form, setForm] = useState({
    name: '',
    address: '',
    latitude: '-6.225014',
    longitude: '106.809570',
    radius_meters: '150',
    location_type: 'branch',
  });

  async function load() {
    const data = await apiFetch<Office[]>('/api/v1/attendance/offices');
    setOffices(data);
  }

  useEffect(() => {
    load();
  }, []);

  function openEdit(o: Office) {
    setEditingId(o.id);
    setForm({
      name: o.name,
      address: o.address,
      latitude: String(o.latitude),
      longitude: String(o.longitude),
      radius_meters: String(o.radius_meters),
      location_type: 'branch',
    });
    setShowModal(true);
  }

  function fillBrowserGps() {
    if (!navigator.geolocation) {
      alert('Browser tidak mendukung Geolocation.');
      return;
    }
    setLocating(true);
    navigator.geolocation.getCurrentPosition(
      (pos) => {
        setForm((prev) => ({
          ...prev,
          latitude: pos.coords.latitude.toFixed(6),
          longitude: pos.coords.longitude.toFixed(6),
        }));
        setLocating(false);
      },
      (err) => {
        alert(`Gagal mengambil lokasi browser: ${err.message}`);
        setLocating(false);
      },
      { enableHighAccuracy: true },
    );
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    const body = {
      name: form.name,
      address: form.address,
      latitude: Number(form.latitude),
      longitude: Number(form.longitude),
      radius_meters: Number(form.radius_meters),
      location_type: form.location_type,
      is_active: true,
    };
    if (editingId) {
      await apiFetch(`/api/v1/admin/offices/${editingId}`, {
        method: 'PUT',
        body: JSON.stringify(body),
      });
    } else {
      await apiFetch('/api/v1/admin/offices', {
        method: 'POST',
        body: JSON.stringify(body),
      });
    }
    setShowModal(false);
    setEditingId(null);
    await load();
  }

  return (
    <div className="space-y-3">
      <div className="erp-panel px-3.5 py-2 flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <MapPin className="w-4 h-4 text-[#0070F2]" />
          <div>
            <h2 className="text-[13px] font-bold uppercase tracking-wide text-slate-900 dark:text-white">
              SITE LOCATIONS & HAVERSINE GEOFENCING
            </h2>
            <p className="text-[10.5px] text-slate-500">
              Master titik koordinat GPS kantor pusat, cabang, dan lokasi proyek beserta radius validasi absensi
            </p>
          </div>
        </div>
        {isHrAdmin && (
          <button
            onClick={() => {
              setEditingId(null);
              setForm({
                name: '',
                address: '',
                latitude: '-6.225014',
                longitude: '106.809570',
                radius_meters: '150',
                location_type: 'branch',
              });
              setShowModal(true);
            }}
            className="erp-btn-primary"
          >
            <Plus className="w-3.5 h-3.5" />
            New Site Location
          </button>
        )}
      </div>

      <div className="erp-panel overflow-hidden">
        <div className="overflow-x-auto">
          <table className="w-full border-collapse">
            <thead>
              <tr>
                <th className="erp-th text-left">Nama Lokasi / Site</th>
                <th className="erp-th text-left">Alamat Operasional</th>
                <th className="erp-th text-center">Latitude</th>
                <th className="erp-th text-center">Longitude</th>
                <th className="erp-th text-center">Radius Geofence</th>
                <th className="erp-th text-center">Peta</th>
                {isHrAdmin && <th className="erp-th text-right">Aksi</th>}
              </tr>
            </thead>
            <tbody>
              {offices.map((o) => (
                <tr key={o.id} className="hover:bg-blue-50/40 dark:hover:bg-slate-800/40">
                  <td className="erp-td font-semibold">{o.name}</td>
                  <td className="erp-td text-slate-600 dark:text-slate-400">{o.address}</td>
                  <td className="erp-td text-center font-mono">{o.latitude.toFixed(6)}</td>
                  <td className="erp-td text-center font-mono">{o.longitude.toFixed(6)}</td>
                  <td className="erp-td text-center">
                    <span className="erp-badge bg-blue-50 dark:bg-blue-950 border-blue-300 text-[#0070F2] font-mono">
                      {o.radius_meters} METER
                    </span>
                  </td>
                  <td className="erp-td text-center">
                    <a
                      href={`https://www.google.com/maps?q=${o.latitude},${o.longitude}`}
                      target="_blank"
                      rel="noreferrer"
                      className="inline-flex items-center gap-1 text-[11px] font-semibold text-[#0070F2] hover:underline"
                    >
                      Maps <ExternalLink className="w-3 h-3" />
                    </a>
                  </td>
                  {isHrAdmin && (
                    <td className="erp-td text-right">
                      <button
                        onClick={() => openEdit(o)}
                        className="erp-btn-secondary h-6 px-2"
                      >
                        <Edit2 className="w-3 h-3" /> Edit
                      </button>
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {showModal && (
        <div className="fixed inset-0 bg-black/55 flex items-center justify-center p-4 z-50">
          <div className="erp-panel w-full max-w-md overflow-hidden">
            <div className="erp-panel-header">
              <span className="erp-panel-title">
                {editingId ? 'EDIT SITE GEOFENCE' : 'CREATE SITE GEOFENCE'}
              </span>
              <button onClick={() => setShowModal(false)}>
                <X className="w-4 h-4" />
              </button>
            </div>
            <form onSubmit={handleSubmit} className="p-4 space-y-3">
              <div>
                <label className="erp-label">Nama Lokasi Kantor / Proyek *</label>
                <input
                  required
                  value={form.name}
                  onChange={(e) => setForm({ ...form, name: e.target.value })}
                  className="erp-input"
                />
              </div>
              <div>
                <label className="erp-label">Alamat Lengkap *</label>
                <input
                  required
                  value={form.address}
                  onChange={(e) => setForm({ ...form, address: e.target.value })}
                  className="erp-input"
                />
              </div>
              <div>
                <label className="erp-label">Klasifikasi Lokasi</label>
                <select
                  value={form.location_type}
                  onChange={(e) => setForm({ ...form, location_type: e.target.value })}
                  className="erp-input"
                >
                  <option value="hq">HQ — Kantor Pusat</option>
                  <option value="branch">BRANCH — Kantor Cabang</option>
                  <option value="project_site">PROJECT_SITE — Area Proyek</option>
                </select>
              </div>
              <button
                type="button"
                onClick={fillBrowserGps}
                disabled={locating}
                className="erp-btn-secondary w-full"
              >
                <LocateFixed className="w-3.5 h-3.5 text-[#0070F2]" />
                {locating ? 'Mengambil Koordinat GPS...' : 'Ambil Titik Koordinat Lokasi Saya Sekarang'}
              </button>
              <div className="grid grid-cols-2 gap-2.5">
                <div>
                  <label className="erp-label">Latitude</label>
                  <input
                    required
                    value={form.latitude}
                    onChange={(e) => setForm({ ...form, latitude: e.target.value })}
                    className="erp-input font-mono"
                  />
                </div>
                <div>
                  <label className="erp-label">Longitude</label>
                  <input
                    required
                    value={form.longitude}
                    onChange={(e) => setForm({ ...form, longitude: e.target.value })}
                    className="erp-input font-mono"
                  />
                </div>
              </div>
              <div>
                <label className="erp-label">Radius Toleransi (Meter)</label>
                <input
                  type="number"
                  min={20}
                  max={5000}
                  required
                  value={form.radius_meters}
                  onChange={(e) => setForm({ ...form, radius_meters: e.target.value })}
                  className="erp-input font-mono"
                />
              </div>
              <div className="pt-2 border-t border-slate-200 dark:border-slate-700 flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setShowModal(false)}
                  className="erp-btn-secondary"
                >
                  Cancel
                </button>
                <button type="submit" className="erp-btn-primary">
                  Save Site
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
