import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
import StatusDot from "./StatusDot.js";
export default _defineComponent({
  __name: "StatusLine",
  props: {
    label: { type: [String, null], required: false },
    tint: { type: null, required: false, default: "var(--weft-color-fgMuted)" },
    dotTint: { type: null, required: false, default: "var(--weft-color-fgMuted)" },
    pending: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-status-line weft-hstack",
        style: { gap: "var(--weft-space-snug)" },
        "aria-label": props.label ?? ""
      }, [
        _createVNode(StatusDot, {
          tint: props.dotTint,
          pending: props.pending
        }, null, 8, ["tint", "pending"]),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({ font: "var(--weft-type-caption)", color: props.tint, "--weft-line-limit": 1 })
        }, _toDisplayString(props.label ?? ""), 5)
      ], 8, _hoisted_1);
    };
  }
});
