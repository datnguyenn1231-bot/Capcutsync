import { useEffect, useMemo, useRef, useState } from 'react';
import {
  API_GROUPS,
  DEFAULT_API_BASE_URL,
  findEndpoint,
  getTotalEndpoints,
  type ApiEndpoint,
} from '../data/apiStudio';

interface ApiResponseState {
  success: boolean;
  status: number;
  duration: number;
  data?: unknown;
  error?: string;
}

function normalizeBaseUrl(url: string) {
  return url.trim().replace(/\/+$/, '');
}

function buildRequestUrl(baseUrl: string, endpoint: ApiEndpoint) {
  return `${normalizeBaseUrl(baseUrl)}${endpoint.path.replace('/v1', '')}`;
}

function getOriginForHealth(baseUrl: string) {
  try {
    return new URL(normalizeBaseUrl(baseUrl)).origin;
  } catch {
    return null;
  }
}

function extractDraftUrl(data: unknown): string | null {
  if (!data || typeof data !== 'object') return null;
  const value = data as Record<string, unknown>;
  if (typeof value.draft_url === 'string') return value.draft_url;
  if (value.data && typeof value.data === 'object') {
    const nested = value.data as Record<string, unknown>;
    if (typeof nested.draft_url === 'string') return nested.draft_url;
  }
  return null;
}

export function ApiStudio() {
  const [baseUrl, setBaseUrl] = useState(() => localStorage.getItem('capcutsync.apiBaseUrl') || DEFAULT_API_BASE_URL);
  const [selectedEndpointId, setSelectedEndpointId] = useState<string | null>(null);
  const [requestBody, setRequestBody] = useState('');
  const [response, setResponse] = useState<ApiResponseState | null>(null);
  const [loading, setLoading] = useState(false);
  const [serverOnline, setServerOnline] = useState(false);
  const [expandedGroups, setExpandedGroups] = useState<Record<string, boolean>>({});
  const responseRef = useRef<HTMLDivElement | null>(null);

  const selectedEndpoint = useMemo(
    () => (selectedEndpointId ? findEndpoint(selectedEndpointId) : null),
    [selectedEndpointId],
  );

  useEffect(() => {
    const initial: Record<string, boolean> = {};
    for (const group of API_GROUPS) initial[group.id] = true;
    setExpandedGroups(initial);

    const first = API_GROUPS[0]?.endpoints[0];
    if (first) {
      setSelectedEndpointId(first.id);
      setRequestBody(JSON.stringify(first.defaultBody, null, 2));
    }
  }, []);

  useEffect(() => {
    localStorage.setItem('capcutsync.apiBaseUrl', normalizeBaseUrl(baseUrl));
  }, [baseUrl]);

  useEffect(() => {
    let active = true;

    const checkHealth = async () => {
      const origin = getOriginForHealth(baseUrl);
      if (!origin) {
        if (active) setServerOnline(false);
        return;
      }

      try {
        const res = await fetch(`${origin}/docs`, { method: 'GET', cache: 'no-store' });
        if (active) setServerOnline(res.status < 500);
      } catch {
        if (active) setServerOnline(false);
      }
    };

    void checkHealth();
    const timer = window.setInterval(() => void checkHealth(), 10000);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [baseUrl]);

  useEffect(() => {
    if (!selectedEndpoint) return;
    setRequestBody(JSON.stringify(selectedEndpoint.defaultBody, null, 2));
    setResponse(null);
  }, [selectedEndpoint]);

  const toggleGroup = (groupId: string) => {
    setExpandedGroups((prev) => ({ ...prev, [groupId]: !prev[groupId] }));
  };

  const handleSendRequest = async () => {
    if (!selectedEndpoint) return;

    setLoading(true);
    setResponse(null);

    try {
      const parsedBody = requestBody.trim() ? JSON.parse(requestBody) : {};
      const url = buildRequestUrl(baseUrl, selectedEndpoint);
      const startedAt = Date.now();
      let res: Response;

      if (selectedEndpoint.method === 'GET') {
        const params = new URLSearchParams();
        Object.entries(parsedBody as Record<string, unknown>).forEach(([key, value]) => {
          if (value !== undefined && value !== null && value !== '') {
            params.set(key, String(value));
          }
        });
        const requestUrl = params.toString() ? `${url}?${params.toString()}` : url;
        res = await fetch(requestUrl, { method: 'GET' });
      } else {
        res = await fetch(url, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(parsedBody),
        });
      }

      const duration = Date.now() - startedAt;
      const text = await res.text();
      let data: unknown = text;

      if (text) {
        try {
          data = JSON.parse(text);
        } catch {
          data = text;
        }
      }

      setResponse({
        success: res.ok,
        status: res.status,
        duration,
        data,
        error: res.ok ? undefined : typeof data === 'string' ? data : 'Request failed',
      });
    } catch (error) {
      setResponse({
        success: false,
        status: 0,
        duration: 0,
        error: error instanceof Error ? `JSON hoac request loi: ${error.message}` : 'Request failed',
      });
    } finally {
      setLoading(false);
      window.setTimeout(() => {
        responseRef.current?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      }, 100);
    }
  };

  const handleCopyResponse = async () => {
    if (!response?.data) return;
    await navigator.clipboard.writeText(JSON.stringify(response.data, null, 2));
  };

  const handleCopyDraftUrl = async () => {
    const draftUrl = extractDraftUrl(response?.data);
    if (!draftUrl) return;
    await navigator.clipboard.writeText(draftUrl);
  };

  return (
    <aside className="api-studio-shell">
      <div className="api-studio-page">
        <div className="api-sidebar">
          <div className="sidebar-header">
            <div>
              <h3>API Studio</h3>
              <p className="sidebar-subtitle">{getTotalEndpoints()} endpoint nang cao</p>
            </div>
            <div className={`server-badge ${serverOnline ? 'online' : 'offline'}`}>
              <span className="status-dot"></span>
              {serverOnline ? 'Online' : 'Offline'}
            </div>
          </div>

          <div className="api-base-url-box">
            <label className="api-base-url-label">Base URL</label>
            <input
              className="api-base-url-input"
              value={baseUrl}
              onChange={(event) => setBaseUrl(event.target.value)}
              placeholder={DEFAULT_API_BASE_URL}
            />
          </div>

          <div className="sidebar-list">
            {API_GROUPS.map((group) => (
              <div className="api-group" key={group.id}>
                <button className="group-header" onClick={() => toggleGroup(group.id)}>
                  <span className="group-icon">{group.icon}</span>
                  <span className="group-name">{group.name}</span>
                  <span className={`group-chevron ${expandedGroups[group.id] ? 'open' : ''}`}>▸</span>
                </button>
                {expandedGroups[group.id] && (
                  <div className="group-endpoints">
                    {group.endpoints.map((endpoint) => (
                      <button
                        key={endpoint.id}
                        className={`endpoint-item ${selectedEndpointId === endpoint.id ? 'active' : ''}`}
                        onClick={() => setSelectedEndpointId(endpoint.id)}
                      >
                        <span className={`method-badge ${endpoint.method.toLowerCase()}`}>{endpoint.method}</span>
                        <span className="endpoint-name">{endpoint.nameVi}</span>
                      </button>
                    ))}
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>

        <div className="api-main">
          {selectedEndpoint ? (
            <div className="api-workspace">
              <div className="ws-header">
                <div className="ws-title-row">
                  <span className={`method-badge large ${selectedEndpoint.method.toLowerCase()}`}>{selectedEndpoint.method}</span>
                  <h2 className="ws-title">{selectedEndpoint.nameVi}</h2>
                </div>
                <p className="ws-desc">{selectedEndpoint.descVi}</p>
                <code className="ws-path">{buildRequestUrl(baseUrl, selectedEndpoint)}</code>
              </div>

              <div className="ws-section">
                <div className="ws-section-header">
                  <h3>Request Body</h3>
                  <button className="btn btn-small api-reset-btn" onClick={() => setRequestBody(JSON.stringify(selectedEndpoint.defaultBody, null, 2))}>
                    Dat lai mac dinh
                  </button>
                </div>
                <textarea className="code-editor" value={requestBody} onChange={(event) => setRequestBody(event.target.value)} spellCheck={false} />
              </div>

              <button className={`btn btn-send ${loading ? 'loading' : ''}`} onClick={handleSendRequest} disabled={loading}>
                {loading ? 'Dang gui...' : 'Gui Request'}
              </button>

              {!serverOnline && (
                <div className="server-warning">
                  Server backend chua online. Hay kiem tra Python API tai localhost:30000.
                </div>
              )}

              {response && (
                <div className={`ws-section response-section ${response.success ? 'success' : 'error'}`} ref={responseRef}>
                  <div className="ws-section-header">
                    <h3>Response</h3>
                    <div className="response-meta">
                      <span className={`status-code ${response.success ? 'ok' : 'err'}`}>{response.status || 'ERR'}</span>
                      <span className="response-time">{response.duration}ms</span>
                      {response.success && <button className="btn btn-small api-copy-btn" onClick={handleCopyResponse}>Copy</button>}
                    </div>
                  </div>

                  <pre className="code-output">
                    {response.success
                      ? JSON.stringify(response.data, null, 2)
                      : `Error: ${response.error ?? 'Request failed'}`}
                  </pre>

                  {response.success && extractDraftUrl(response.data) && (
                    <div className="quick-url-bar">
                      <div className="quick-url-label">draft_url</div>
                      <code className="quick-url-value">{extractDraftUrl(response.data)}</code>
                      <button className="btn btn-small api-copy-btn" onClick={handleCopyDraftUrl}>Copy URL</button>
                    </div>
                  )}
                </div>
              )}
            </div>
          ) : (
            <div className="api-empty">
              <div className="empty-icon">🧪</div>
              <h2>API Studio</h2>
              <p>Chon mot endpoint o cot trai de bat dau test.</p>
            </div>
          )}
        </div>
      </div>
    </aside>
  );
}
