/** Draw a schema node. Tailwind is allowed in this package only. */

export interface FieldNode {
  type: "field";
  key: string;
  component: string;
  props: Record<string, unknown>;
}

export function renderField(node: FieldNode): string {
  const live = node.props.live === true ? " data-live" : "";
  return `<input name="${node.key}" data-component="${node.component}"${live} />`;
}
