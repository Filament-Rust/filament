/** Types of the panel JSON protocol. Keep them aligned with the Rust `Node` enum. */

export type Node =
  | { type: "section"; label: string; children: Node[] }
  | { type: "tabs"; tabs: { label: string; children: Node[] }[] }
  | { type: "grid"; columns: number; children: Node[] }
  | { type: "field"; key: string; component: string; props: Record<string, unknown> }
  | { type: "text"; key: string; label: string };

export interface LiveRequest {
  state: Record<string, unknown>;
  event: string;
}

export interface LiveResponse {
  state: Record<string, unknown>;
  tree: Node[];
}

export interface Shell {
  id: string;
  brand: string;
  navigation: string[];
  darkMode: boolean;
}
