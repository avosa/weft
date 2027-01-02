import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-lane-note weft-hstack",
  style: {
    "padding-inline": "var(--weft-space-xs)",
    "padding-block": "var(--weft-space-xxs)",
    background: "var(--weft-color-inkSoft)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", "font-weight": 600, color: "var(--weft-color-onMedia)" }
};
export default _defineComponent({
  __name: "LaneNote",
  props: {
    said: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.said), 1)
      ]);
    };
  }
});
