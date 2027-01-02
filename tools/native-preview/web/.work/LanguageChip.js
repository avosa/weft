import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-inline": "var(--weft-space-sm)",
    height: "34px",
    background: "var(--weft-color-surface)",
    border: "1px solid var(--weft-color-border)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "LanguageChip",
  props: {
    language: { type: String, required: true },
    label: { type: String, required: true },
    open: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-language-chip weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: "globe",
            tint: "var(--weft-color-fg)",
            size: 13
          }),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.language), 1),
          _createVNode(Icon, {
            name: "chevron-down",
            tint: "var(--weft-color-fg)",
            size: 13,
            style: _normalizeStyle({ transform: `rotate(${props.open ? 180 : 0}deg)` })
          }, null, 8, ["style"])
        ])
      ], 8, _hoisted_1);
    };
  }
});
