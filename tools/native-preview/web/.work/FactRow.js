import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
export default _defineComponent({
  __name: "FactRow",
  props: {
    label: { type: String, required: true },
    value: { type: String, required: true },
    weight: { type: String, required: false, default: "sum" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-fact-row weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-xs)",
          padding: props.weight === "standsOut" ? "var(--weft-space-md)" : props.weight === "fact" ? 18 : "var(--weft-space-xxs)",
          background: props.weight === "standsOut" ? "var(--weft-color-irisSoft)" : props.weight === "fact" ? "var(--weft-color-surface)" : "var(--weft-color-clear)",
          "border-radius": props.weight === "standsOut" || props.weight === "fact" ? "var(--weft-radius-lg)" : "var(--weft-radius-none)",
          width: "100%",
          "justify-content": "center"
        }),
        role: "group"
      }, [
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: props.weight === "part" ? "var(--weft-type-caption)" : "var(--weft-type-callout)",
            "font-weight": props.weight === "fact" ? 400 : 600,
            color: props.weight === "part" || props.weight === "fact" ? "var(--weft-color-fgMuted)" : props.weight === "standsOut" ? "var(--weft-color-irisDeep)" : "var(--weft-color-fg)"
          })
        }, _toDisplayString(props.label), 5),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: props.weight === "standsOut" ? "var(--weft-type-title)" : props.weight === "part" ? "var(--weft-type-caption)" : "var(--weft-type-callout)",
            "font-weight": 600,
            color: props.weight === "part" ? "var(--weft-color-fgMuted)" : props.weight === "standsOut" ? "var(--weft-color-irisDeep)" : "var(--weft-color-fg)",
            "--weft-line-limit": 1
          })
        }, _toDisplayString(props.value), 5)
      ], 4);
    };
  }
});
