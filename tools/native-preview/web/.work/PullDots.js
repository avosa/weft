import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import PullSeat from "./PullSeat.js";
export default _defineComponent({
  __name: "PullDots",
  props: {
    filled: { type: Number, required: false, default: 0 },
    running: { type: Boolean, required: false, default: false },
    held: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-pull-dots weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-xxs)",
          height: "24px",
          padding: "var(--weft-space-sm)",
          background: props.held ? "var(--weft-color-accentSubtle)" : "var(--weft-color-clear)",
          "border-radius": "var(--weft-radius-pill)",
          "box-shadow": "0 1px 1.5px var(--weft-color-cast)"
        }),
        "aria-hidden": "true"
      }, [
        _createVNode(PullSeat, {
          tint: "var(--weft-color-irisMid)",
          after: "var(--weft-duration-none)",
          share: props.filled * 3,
          running: props.running
        }, null, 8, ["share", "running"]),
        _createVNode(PullSeat, {
          tint: "var(--weft-color-accent)",
          after: "var(--weft-duration-tint)",
          share: props.filled * 3 - 1,
          running: props.running
        }, null, 8, ["share", "running"]),
        _createVNode(PullSeat, {
          tint: "var(--weft-color-accentStrong)",
          after: "var(--weft-duration-place)",
          share: props.filled * 3 - 2,
          running: props.running
        }, null, 8, ["share", "running"])
      ], 4);
    };
  }
});
