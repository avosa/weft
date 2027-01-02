import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
export default _defineComponent({
  __name: "Chip",
  props: {
    word: { type: String, required: true },
    label: { type: String, required: true },
    on: { type: Boolean, required: false, default: false },
    tone: { type: null, required: false, default: "var(--weft-color-accent)" }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-chip weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-caption)",
            "font-weight": 800,
            color: props.on ? "var(--weft-color-onAccent)" : "var(--weft-color-fg)",
            "padding-inline": "var(--weft-space-sm)",
            height: "32px",
            background: props.on ? props.tone : "var(--weft-color-surface2)",
            "border-radius": "var(--weft-radius-pill)",
            "align-content": "center"
          })
        }, _toDisplayString(props.word), 5)
      ], 8, _hoisted_1);
    };
  }
});
