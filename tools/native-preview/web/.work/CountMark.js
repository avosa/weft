import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "CountMark",
  props: {
    mark: { type: String, required: true },
    value: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-fgMuted)" },
    alone: { type: Boolean, required: false, default: false },
    ground: { type: null, required: false, default: "var(--weft-color-inkSoft)" },
    large: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-count-mark weft-hstack",
        style: _normalizeStyle({
          gap: props.large ? 6 : "var(--weft-space-xxs)",
          "padding-inline-start": props.large ? 11 : props.alone ? "var(--weft-space-xs)" : "var(--weft-space-none)",
          "padding-inline-end": props.large ? 15 : props.alone ? "var(--weft-space-xs)" : "var(--weft-space-none)",
          "padding-block": props.large ? 7 : props.alone ? "var(--weft-space-xxs)" : "var(--weft-space-none)",
          background: props.alone ? props.ground : "var(--weft-color-clear)",
          "border-radius": props.alone ? "var(--weft-radius-pill)" : "var(--weft-radius-none)"
        })
      }, [
        _createVNode(Icon, {
          name: props.mark,
          tint: props.tint,
          size: props.large ? 16 : 13
        }, null, 8, ["name", "tint", "size"]),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: props.large ? "var(--weft-type-headline)" : props.alone ? "var(--weft-type-footnote)" : "var(--weft-type-caption)",
            "font-weight": props.alone ? 800 : 700,
            color: props.alone ? props.tint : "var(--weft-color-fgMuted)",
            "font-variant-numeric": "tabular-nums"
          })
        }, _toDisplayString(props.value), 5)
      ], 4);
    };
  }
});
