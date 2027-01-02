import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  key: 0,
  class: "weft-scroll weft-scroll-across"
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-none)" }
};
const _hoisted_4 = {
  key: 1,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-none)", width: "100%" }
};
export default _defineComponent({
  __name: "PickStrip",
  props: {
    label: { type: String, required: true },
    scrolls: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-pick-strip weft-zstack",
        style: {
          padding: "var(--weft-space-fine3)",
          width: "100%",
          background: "var(--weft-color-surface2)",
          "border-radius": "var(--weft-radius-pill)"
        },
        "aria-label": props.label,
        role: "group"
      }, [
        props.scrolls ? (_openBlock(), _createElementBlock("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            _renderSlot(_ctx.$slots, "default")
          ])
        ])) : (_openBlock(), _createElementBlock("div", _hoisted_4, [
          _renderSlot(_ctx.$slots, "default")
        ]))
      ], 8, _hoisted_1);
    };
  }
});
