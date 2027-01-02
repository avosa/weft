import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  key: 0,
  class: "weft-state-mark weft-zstack",
  style: {
    width: "48px",
    height: "48px",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-pill)"
  },
  "aria-hidden": "true"
};
const _hoisted_2 = {
  key: 1,
  class: "weft-state-mark weft-zstack",
  style: {
    width: "64px",
    height: "64px",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-pill)"
  },
  "aria-hidden": "true"
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "StateMark",
  props: {
    name: { type: String, required: true },
    small: { type: Boolean, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return props.small ? (_openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(Icon, {
          name: props.name
        }, null, 8, ["name"])
      ])) : (_openBlock(), _createElementBlock("div", _hoisted_2, [
        _createVNode(Icon, {
          name: props.name
        }, null, 8, ["name"])
      ]));
    };
  }
});
