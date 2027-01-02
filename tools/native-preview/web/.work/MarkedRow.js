import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementVNode as _createElementVNode, renderSlot as _renderSlot, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-marked-row weft-hstack",
  style: { gap: "var(--weft-space-fine10)", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-zstack",
  style: { width: "26px", flex: "none" },
  "aria-hidden": "true"
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MarkedRow",
  props: {
    mark: { type: String, required: true },
    following: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          !props.following ? (_openBlock(), _createBlock(Icon, {
            key: 0,
            name: props.mark,
            tint: "var(--weft-color-fgMuted)",
            size: 15
          }, null, 8, ["name"])) : _createCommentVNode("v-if", true)
        ]),
        _renderSlot(_ctx.$slots, "default")
      ]);
    };
  }
});
