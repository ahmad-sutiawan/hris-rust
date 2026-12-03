import React, { useEffect, useState } from 'react';
import { ExternalLink, LocateFixed, MapPin, Plus, X } from 'lucide-react';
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
    <div className="space-y-5">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-extrabold">Lokasi Kantor & Radius Geofencing</h2>
          <p className="text-sm text-slate-500">
            Atur titik GPS kantor, cabang, dan proyek beserta toleransi radius (meter)
          </p>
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
            className="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white text-sm font-semibold"
          >
            <Plus className="w-4 h-4" />
            Tambah Lokasi
          </button>
        )}
      </div>

      <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-4">
        {offices.map((o) => (
          <div
            key={o.id}
            className="bg-white dark:bg-slate-900 rounded-2xl border border-slate-200 dark:border-slate-800 p-5 flex flex-col justify-between"
          >
            <div>
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2">
                  <MapPin className="w-5 h-5 text-indigo-600 shrink-0" />
                  <h3 className="font-bold">{o.name}</h3>
                </div>
                <span className="px-2.5 py-0.5 rounded-full text-xs font-bold bg-indigo-50 dark:bg-indigo-950 text-indigo-700 dark:text-indigo-300 tabular-nums">
                  {o.radius_meters} m
                </span>
              </div>
              <p className="text-xs text-slate-500 mt-2">{o.address}</p>
              <div className="flex items-center justify-between mt-3">
                <p className="text-xs font-mono text-slate-400">
                  {o.latitude.toFixed(5)}, {o.longitude.toFixed(5)}
                </p>
                <a
                  href={`https://www.google.com/maps?q=${o.latitude},${o.longitude}`}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 text-xs text-indigo-600 hover:underline font-semibold"
                >
                  Peta <ExternalLink className="w-3 h-3" />
                </a>
              </div>
            </div>
            {isHrAdmin && (
              <button
                onClick={() => openEdit(o)}
                className="mt-4 w-full py-2 rounded-xl border border-slate-200 dark:border-slate-700 text-xs font-semibold hover:bg-slate-50 dark:hover:bg-slate-800"
              >
                Edit Koordinat & Radius
              </button>
            )}
          </div>
        ))}
      </div>

      {showModal && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center p-4 z-50">
          <div className="bg-white dark:bg-slate-900 rounded-2xl max-w-md w-full p-6">
            <div className="flex justify-between items-center mb-4">
              <h3 className="text-lg font-bold">
                {editingId ? 'Edit Lokasi Kantor' : 'Tambah Lokasi Baru'}
              </h3>
              <button onClick={() => setShowModal(false)}>
                <X className="w-5 h-5" />
              </button>
            </div>
            <form onSubmit={handleSubmit} className="space-y-3 text-sm">
              <input
                placeholder="Nama Kantor / Proyek"
                required
                value={form.name}
                onChange={(e) => setForm({ ...form, name: e.target.value })}
                className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <input
                placeholder="Alamat Lengkap"
                required
                value={form.address}
                onChange={(e) => setForm({ ...form, address: e.target.value })}
                className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
              />
              <select
                value={form.location_type}
                onChange={(e) => setForm({ ...form, location_type: e.target.value })}
                className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800"
              >
                <option value="hq">Headquarters (Kantor Pusat)</option>
                <option value="branch">Branch (Kantor Cabang)</option>
                <option value="project_site">Project Site (Area Proyek)</option>
              </select>
              <button
                type="button"
                onClick={fillBrowserGps}
                disabled={locating}
                className="w-full py-2 rounded-xl bg-teal-50 dark:bg-teal-950/60 text-teal-700 dark:text-teal-300 font-semibold text-xs inline-flex items-center justify-center gap-1.5 hover:bg-teal-100"
              >
                <LocateFixed className="w-4 h-4" />
                {locating ? 'Mengambil GPS...' : 'Gunakan Titik Lokasi Saya Saat Ini'}
              </button>
              <div className="grid grid-cols-2 gap-3">
                <input
                  placeholder="Latitude"
                  required
                  value={form.latitude}
                  onChange={(e) => setForm({ ...form, latitude: e.target.value })}
                  className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
                />
                <input
                  placeholder="Longitude"
                  required
                  value={form.longitude}
                  onChange={(e) => setForm({ ...form, longitude: e.target.value })}
                  className="px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-500 mb-1">Radius Toleransi (meter)</label>
                <input
                  type="number"
                  min={20}
                  max={5000}
                  required
                  value={form.radius_meters}
                  onChange={(e) => setForm({ ...form, radius_meters: e.target.value })}
                  className="w-full px-3 py-2 rounded-xl border border-slate-200 dark:border-slate-700 bg-transparent"
                />
              </div>
              <button
                type="submit"
                className="w-full py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white font-semibold"
              >
                Simpan Lokasi
              </button>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
