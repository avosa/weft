import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-point-row weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-md)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    width: "34px",
    flex: "none",
    height: "34px",
    background: "var(--weft-color-irisWash)",
    "border-radius": "var(--weft-radius-sm)",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-label)", color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PointRow",
  props: {
    mark: { type: String, required: true },
    name: { type: String, required: true },
    said: { type: String, required: true }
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
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.name), 1),
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.said), 1)
        ])
      ]);
    };
  }
});
