import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-lane-quiet weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    "padding-inline": "var(--weft-space-xs)",
    "padding-block": "var(--weft-space-xxs)",
    background: "var(--weft-color-inkSoft)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-onMediaMuted)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "LaneQuiet",
  props: {
    name: { type: String, required: true },
    mark: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.name), 1),
        _createVNode(Icon, {
          name: props.mark,
          tint: "var(--weft-color-onMediaMuted)",
          size: 13
        }, null, 8, ["name"])
      ]);
    };
  }
});
