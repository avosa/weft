import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-spent-row weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
export default _defineComponent({
  __name: "SpentRow",
  props: {
    name: { type: String, required: true },
    spent: { type: String, required: true },
    tone: { type: null, required: false, default: "var(--weft-color-accent)" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: "10px",
            flex: "none",
            height: "10px",
            background: props.tone,
            "border-radius": "var(--weft-radius-pill)"
          })
        }, [..._cache[0] || (_cache[0] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])], 4),
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.name), 1),
        _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("span", _hoisted_3, _toDisplayString(props.spent), 1)
      ]);
    };
  }
});
