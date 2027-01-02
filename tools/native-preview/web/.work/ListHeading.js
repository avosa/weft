import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-list-heading weft-hstack",
  style: { gap: "var(--weft-space-xxs)", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 800, color: "var(--weft-color-fg)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-fgMuted)" }
};
export default _defineComponent({
  __name: "ListHeading",
  props: {
    word: { type: String, required: true },
    count: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.word), 1),
        _createElementVNode("span", _hoisted_3, _toDisplayString(props.count), 1),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
      ]);
    };
  }
});
