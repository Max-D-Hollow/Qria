const $ = (s) => document.querySelector(s);
const roomsMac = $('#rooms-mac');
const roomsArch = $('#rooms-arch');
const roomsDelfos = $('#rooms-delfos');
const detailBody = $('#detailBody');
const agentsList = $('#agentsList');
const statusDot = $('#statusDot');
const statusText = $('#statusText');

let MODEL = null;
let PRESENCE = null;
let selectedRoomId = null;

function esc(s) { return String(s ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c])); }

function setStatus(ok, text) {
  statusDot.className = 'dot ' + (ok ? 'on' : 'off');
  statusText.textContent = text;
}

function fmtState(id) {
  const p = PRESENCE?.[id];
  const state = p?.state || 'desconocido';
  return `<span class="badge ${esc(state)}">${esc(state)}</span>`;
}

function agentById(id) { return MODEL?.agents?.find(a => a.id === id); }

function roomTag(room) {
  if (room.domain === 'mac') return '<span class="tag mac">mac</span>';
  if (room.domain === 'arch') return '<span class="tag arch">arch</span>';
  if (room.domain === 'delfos') return '<span class="tag delfos">delfos</span>';
  return '<span class="tag master">privada</span>';
}

function renderRooms() {
  const buckets = { mac: [], arch: [], delfos: [], local: [] };
  for (const room of MODEL.rooms) {
    const key = room.domain === 'mac' ? 'mac' : room.domain === 'arch' ? 'arch' : room.domain === 'delfos' ? 'delfos' : 'local';
    buckets[key].push(room);
  }
  // Maxasum private room goes to mac column visually but tagged private
  const macRooms = [...buckets.local, ...buckets.mac];
  roomsMac.innerHTML = macRooms.map(roomCard).join('');
  roomsArch.innerHTML = buckets.arch.map(roomCard).join('');
  roomsDelfos.innerHTML = buckets.delfos.map(roomCard).join('');
  document.querySelectorAll('.room').forEach(el => {
    el.addEventListener('click', () => selectRoom(el.dataset.id));
  });
}

function roomCard(room) {
  const sel = room.id === selectedRoomId ? ' selected' : '';
  const members = (room.members || []).filter(m => m !== 'maxasum').length;
  return `
    <article class="room${sel}" data-id="${esc(room.id)}">
      <div class="kind">${esc(room.kind)}</div>
      <h3>${esc(room.name)}</h3>
      <p>${esc(room.desc || '')}</p>
      <div class="meta">
        ${roomTag(room)}
        <span class="tag">${members} agente(s)</span>
      </div>
    </article>`;
}

function renderAgents() {
  const items = [];
  // Maxasum first
  items.push(`
    <div class="agent-row" data-agent="maxasum">
      <div class="left">
        <div class="agent-sigil" style="border-color:rgba(134,239,172,.4);color:#bbf7d0">M</div>
        <div>
          <div class="agent-name">Maxasum D.Hollow</div>
          <div class="agent-meta">Master · acceso total</div>
        </div>
      </div>
      ${fmtState('maxasum')}
    </div>`);
  for (const a of MODEL.agents) {
    const realm = MODEL.realms.find(r => r.id === a.realm);
    items.push(`
      <div class="agent-row" data-agent="${esc(a.id)}">
        <div class="left">
          <div class="agent-sigil">${esc(a.sigil || '?')}</div>
          <div>
            <div class="agent-name">${esc(a.name)}</div>
            <div class="agent-meta">${esc(realm?.label || a.realm)} · ${esc(a.role)}</div>
          </div>
        </div>
        ${fmtState(a.id)}
      </div>`);
  }
  agentsList.innerHTML = items.join('');
  agentsList.querySelectorAll('.agent-row').forEach(el => {
    el.addEventListener('click', () => selectAgent(el.dataset.agent));
  });
}

function selectRoom(id) {
  selectedRoomId = id;
  renderRooms();
  const room = MODEL.rooms.find(r => r.id === id);
  if (!room) return;
  const memberRows = (room.members || []).map(mid => {
    if (mid === 'maxasum') return `<div class="member"><div class="name">Maxasum D.Hollow</div><div class="role">Master</div><div style="margin-top:8px">${fmtState('maxasum')}</div></div>`;
    const a = agentById(mid);
    if (!a) return `<div class="member"><div class="name">${esc(mid)}</div></div>`;
    const realm = MODEL.realms.find(r => r.id === a.realm);
    return `<div class="member"><div class="name">${esc(a.name)}</div><div class="role">${esc(realm?.label || a.realm)}</div><div style="margin-top:8px">${fmtState(a.id)}</div></div>`;
  }).join('');

  detailBody.innerHTML = `
    <div class="kv">
      <div class="k">Sala</div><div class="v">${esc(room.name)}</div>
      <div class="k">ID</div><div class="v"><code>${esc(room.id)}</code></div>
      <div class="k">Tipo</div><div class="v">${esc(room.kind)}</div>
      <div class="k">Dominio</div><div class="v">${esc(room.domain)}</div>
      <div class="k">Descripción</div><div class="v">${esc(room.desc || '')}</div>
    </div>
    <div class="section-head mt"><h2>Miembros</h2></div>
    <div class="members">${memberRows}</div>
    <p class="muted" style="margin-top:14px">v0.0.1: vista de solo lectura. Sin acciones con efecto.</p>
  `;
}

function selectAgent(id) {
  if (id === 'maxasum') {
    detailBody.innerHTML = `
      <div class="kv">
        <div class="k">Identidad</div><div class="v">Maxasum D.Hollow</div>
        <div class="k">Rol</div><div class="v">Master / Amo / Señor</div>
        <div class="k">Acceso</div><div class="v">Total (todas las salas)</div>
        <div class="k">Estado</div><div class="v">${fmtState('maxasum')}</div>
      </div>`;
    return;
  }
  const a = agentById(id);
  if (!a) return;
  const realm = MODEL.realms.find(r => r.id === a.realm);
  const rooms = MODEL.rooms.filter(r => (r.members || []).includes(id)).map(r => r.name).join(', ');
  detailBody.innerHTML = `
    <div class="kv">
      <div class="k">Agente</div><div class="v">${esc(a.name)}</div>
      <div class="k">ID</div><div class="v"><code>${esc(a.id)}</code></div>
      <div class="k">Reino</div><div class="v">${esc(realm?.label || a.realm)}</div>
      <div class="k">Rol</div><div class="v">${esc(a.role)}</div>
      <div class="k">Estado</div><div class="v">${fmtState(a.id)}</div>
      <div class="k">Salas</div><div class="v">${esc(rooms || '—')}</div>
    </div>
    <p class="muted" style="margin-top:14px">Sin señal real de sesión: estado desconocido (no fingido).</p>`;
}

async function boot() {
  $('#clock').textContent = new Date().toLocaleString('es-ES');
  setInterval(() => { $('#clock').textContent = new Date().toLocaleString('es-ES'); }, 1000);
  try {
    const [modelRes, presRes, statusRes] = await Promise.all([
      fetch('/api/model'), fetch('/api/presence'), fetch('/api/status')
    ]);
    if (!modelRes.ok || !presRes.ok) throw new Error('API no disponible');
    MODEL = await modelRes.json();
    PRESENCE = await presRes.json();
    const status = statusRes.ok ? await statusRes.json() : null;
    if (status) $('#ver').textContent = `v${status.version}`;
    setStatus(true, `broker activo · v${status?.version || '0.0.1'}`);
    renderRooms();
    renderAgents();
  } catch (e) {
    setStatus(false, 'sin conexión con broker');
    detailBody.innerHTML = `<div class="empty"><p>No se pudo cargar el modelo.</p><p class="muted">${esc(e.message)}</p><p class="muted">Ejecuta <code>./scripts/qria up</code> desde <code>~/Qria</code>.</p></div>`;
  }
}
boot();
