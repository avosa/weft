import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "StatMark",
  props: {
    mark: { type: String, required: true },
    value: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-onMedia)" },
    ink: { type: null, required: false, default: "var(--weft-color-onMedia)" },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-stat-mark weft-vstack",
        style: { gap: "var(--weft-space-xxs)" },
        "aria-label": props.label,
        role: "group"
      }, [
        _createVNode(Icon, {
          name: props.mark,
          tint: props.tint,
          size: 13
        }, null, 8, ["name", "tint"]),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-headline)",
            "font-weight": 800,
            color: props.ink,
            "font-variant-numeric": "tabular-nums"
          })
        }, _toDisplayString(props.value), 5)
      ], 8, _hoisted_1);
    };
  }
});
