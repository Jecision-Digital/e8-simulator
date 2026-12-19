#!/usr/bin/env python3
"""零依賴讀取 e8-simulator 的 .e8bin / .e8mesh（純 stdlib；numpy 可選）。"""
import struct, sys, pathlib

E8BIN_HEADER = struct.Struct("<8sIIQ8s")  # magic, record_size, flags, count, reserved
FIELDS = ["id","stage_reached","verdict","window_kind"] + [
    "w0","sigma_w","kappa_perp","a_tau","dsi_amp","m_gamma","c_em_sq",
    "z_harm","max_norm_residual","total_chi2","voronoi_div_err"]
E8BIN_RECORD = struct.Struct("<QBBB5x" + "d"*11)
E8MESH_HEADER = struct.Struct("<8sQQQ")

def read_e8bin(path):
    data = pathlib.Path(path).read_bytes()
    if len(data) < 32: raise ValueError("truncated .e8bin header")
    magic, record_size, flags, count, _ = E8BIN_HEADER.unpack_from(data, 0)
    if magic != b"E8SIM001" or record_size != 104:
        raise ValueError(f"bad .e8bin header: magic={magic!r} record_size={record_size}")
    if len(data) != 32 + count * 104:
        raise ValueError(f"length mismatch: {len(data)} vs {32 + count*104}")
    records = [E8BIN_RECORD.unpack_from(data, 32 + i*104) for i in range(count)]
    return flags, records

def read_e8mesh(path):
    data = pathlib.Path(path).read_bytes()
    if len(data) < 32: raise ValueError("truncated .e8mesh header")
    magic, frame_id, nv, ne = E8MESH_HEADER.unpack_from(data, 0)
    if magic != b"E8MESH01": raise ValueError(f"bad .e8mesh magic {magic!r}")
    off = 32
    coords = [struct.unpack_from("<3d", data, off + i*24) for i in range(nv)]
    off += nv*24
    perp = [struct.unpack_from("<3d", data, off + i*24) for i in range(nv)]
    off += nv*24
    weight = struct.unpack_from(f"<{nv}d", data, off); off += nv*8
    star0 = struct.unpack_from(f"<{nv}d", data, off); off += nv*8
    eu = struct.unpack_from(f"<{ne}I", data, off); off += ne*4
    ev = struct.unpack_from(f"<{ne}I", data, off); off += ne*4
    star1 = struct.unpack_from(f"<{ne}d", data, off)
    return frame_id, nv, ne, coords, weight, star0, eu, ev, star1

def main(argv):
    if not argv:
        print("usage: python3 scripts/e8bin_reader.py <file.e8bin|file.e8mesh>"); return 2
    path = pathlib.Path(argv[0])
    try:
        if path.suffix == ".e8bin":
            flags, records = read_e8bin(path)
            print(f".e8bin {path}  flags={flags} records={len(records)}")
            print("  id,stage,verdict,dsi_amp,m_gamma,c_em_sq")
            for r in records[:10]:
                print(f"  {r[0]},{r[1]},{r[2]},{r[4+4]:.6e},{r[4+5]:.6e},{r[4+6]:.6e}")
            try:
                import numpy as np
                raw = np.memmap(path, dtype=np.uint8, mode="r", offset=32)
                print(f"  numpy memmap available: {raw.shape[0]} bytes body")
            except Exception:
                pass
        elif path.suffix == ".e8mesh":
            frame_id, nv, ne, *_ = read_e8mesh(path)
            print(f".e8mesh {path}  frame={frame_id} vertices={nv} edges={ne}")
        else:
            print(f"unsupported file: {path}"); return 2
    except Exception as exc:
        print(f"error: {exc}"); return 1
    return 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))