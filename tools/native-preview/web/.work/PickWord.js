import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label", "aria-pressed"];
export default _defineComponent({
  __name: "PickWord",
  props: {
    word: { type: String, required: true },
    on: { type: Boolean, required: false, default: false },
    gone: { type: Boolean, required: false, default: false },
    even: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-pick-word weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: _normalizeStyle({ width: props.even ? "100%" : "auto" }),
        "aria-label": props.word,
        "aria-pressed": props.on
      }, [
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-footnote)",
            "font-weight": 700,
            color: props.gone ? "var(--weft-color-fgSubtle)" : "var(--weft-color-fg)",
            "--weft-line-limit": 1,
            "padding-inline": "var(--weft-space-fine14)",
            height: "36px",
            width: props.even ? "100%" : "auto",
            background: props.on ? "var(--weft-color-surface)" : "var(--weft-color-clear)",
            "border-radius": "var(--weft-radius-pill)",
            "box-shadow": `0 2px 6px ${props.on ? "var(--weft-color-lift)" : "var(--weft-color-clear)"}`,
            "align-content": "center"
          })
        }, _toDisplayString(props.word), 5)
      ], 12, _hoisted_1);
    };
  }
});
