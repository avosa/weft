import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-replay-mark weft-hstack",
  style: { gap: "var(--weft-space-none)", width: "100%", "justify-content": "center" }
};
export default _defineComponent({
  __name: "ReplayMark",
  props: {
    at: { type: Number, required: true },
    kind: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-none)",
            flex: `${props.at} 1 0%`,
            "min-width": "0",
            transition: "flex-grow 0.5s ease-out",
            height: "12px"
          })
        }, [..._cache[0] || (_cache[0] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])], 4),
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            width: "4px",
            flex: "none",
            height: "12px",
            background: props.kind === "round" ? "var(--weft-color-iris)" : props.kind === "gift" ? "var(--weft-color-warning)" : "var(--weft-color-accent)",
            "border-radius": "var(--weft-radius-pill)",
            "justify-content": "center"
          })
        }, [..._cache[1] || (_cache[1] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])], 4),
        _cache[2] || (_cache[2] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
      ]);
    };
  }
});
