import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-way-tile-face weft-vstack",
  style: { gap: "var(--weft-space-xs)", width: "64px" }
};
const _hoisted_2 = {
  class: "weft-zstack",
  style: {
    width: "56px",
    height: "56px",
    flex: "none",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-xl)"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-micro)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "WayTileFace",
  props: {
    word: { type: String, required: true },
    mark: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: props.mark,
            tint: "var(--weft-color-iris)",
            size: 13
          }, null, 8, ["name"])
        ]),
        _createElementVNode("span", _hoisted_3, _toDisplayString(props.word), 1)
      ]);
    };
  }
});
