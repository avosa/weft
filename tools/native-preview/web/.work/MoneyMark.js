import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-money-mark weft-zstack",
  style: {
    width: "36px",
    height: "36px",
    background: "var(--weft-gradient-money)",
    "border-radius": "var(--weft-radius-md)"
  },
  "aria-hidden": "true"
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MoneyMark",
  props: {
    name: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(Icon, {
          name: props.name,
          tint: "var(--weft-color-onAccent)",
          size: 13
        }, null, 8, ["name"])
      ]);
    };
  }
});
