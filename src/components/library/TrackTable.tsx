const COLUMNS = [
  { label: "#", width: 48 },
  { label: "File name", width: 180 },
  { label: "Title", width: 240 },
  { label: "Artist", width: 180 },
  { label: "Album", width: 220 },
  { label: "Duration", width: 80 },
  { label: "Format", width: 70 },
  { label: "Bitrate", width: 80 },
];

/** Column layout of the main table. Rows arrive with the library. */
export function TrackTable() {
  const width = COLUMNS.reduce((sum, c) => sum + c.width, 0);
  return (
    <div className="min-h-0 flex-1 overflow-auto">
      <table className="min-w-full table-fixed border-collapse text-left" style={{ width }}>
        <colgroup>
          {COLUMNS.map((c) => <col key={c.label} style={{ width: c.width }} />)}
        </colgroup>
        <thead className="sticky top-0 bg-toolbar text-xs text-muted">
          <tr>
            {COLUMNS.map((c) => (
              <th key={c.label} scope="col" className="truncate border-r border-b border-line px-2 py-1 font-semibold">
                {c.label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          <tr>
            <td colSpan={COLUMNS.length} className="px-2 py-2 text-muted">No tracks indexed.</td>
          </tr>
        </tbody>
      </table>
    </div>
  );
}
