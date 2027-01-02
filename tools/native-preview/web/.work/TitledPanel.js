import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-titled-panel weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-xs)",
    "padding-inline": "var(--weft-space-fine18)",
    "padding-block": "var(--weft-space-md)",
    width: "100%",
    background: "var(--weft-color-surface)",
    "border-radius": "var(--weft-radius-xl)"
  }
};
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    "letter-spacing": "0.6px",
    color: "var(--weft-color-fgMuted)"
  }
};
export default _defineComponent({
  __name: "TitledPanel",
  props: {
    word: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.word), 1),
        _renderSlot(_ctx.$slots, "default")
      ]);
    };
  }
});
