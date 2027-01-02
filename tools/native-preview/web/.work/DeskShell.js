import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createElementVNode as _createElementVNode, Fragment as _Fragment } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    flex: "1 1 0%",
    "min-width": "0",
    height: "100%",
    background: "var(--weft-color-canvas)",
    "justify-content": "center"
  }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = {
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    flex: "1 1 0%",
    "min-width": "0",
    height: "100%",
    background: "var(--weft-color-canvas)",
    "justify-content": "center"
  }
};
import { useWeftWidth, weftPick } from "./weft-width.ts";
export default _defineComponent({
  __name: "DeskShell",
  props: {
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    const weftWidth = useWeftWidth();
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock(_Fragment, null, [
        _unref(weftWidth) === "compact" || _unref(weftWidth) === "medium" ? (_openBlock(), _createElementBlock("div", {
          key: 0,
          class: "weft-vstack",
          style: { width: "100%", height: "100%", "justify-content": "center" },
          "aria-label": props.label
        }, [
          _renderSlot(_ctx.$slots, "stage")
        ], 8, _hoisted_1)) : _createCommentVNode("v-if", true),
        _unref(weftWidth) === "expanded" ? (_openBlock(), _createElementBlock("div", {
          key: 1,
          class: "weft-hstack",
          style: { gap: "var(--weft-space-none)", width: "100%", height: "100%", "justify-content": "center" },
          "aria-label": props.label
        }, [
          _renderSlot(_ctx.$slots, "rail"),
          _createElementVNode("div", _hoisted_3, [
            _renderSlot(_ctx.$slots, "stage")
          ])
        ], 8, _hoisted_2)) : _createCommentVNode("v-if", true),
        _unref(weftWidth) === "large" || _unref(weftWidth) === "xlarge" ? (_openBlock(), _createElementBlock("div", {
          key: 2,
          class: "weft-hstack",
          style: { gap: "var(--weft-space-none)", width: "100%", height: "100%", "justify-content": "center" },
          "aria-label": props.label
        }, [
          _renderSlot(_ctx.$slots, "rail"),
          _createElementVNode("div", _hoisted_5, [
            _renderSlot(_ctx.$slots, "stage")
          ]),
          _renderSlot(_ctx.$slots, "aside")
        ], 8, _hoisted_4)) : _createCommentVNode("v-if", true)
      ], 64);
    };
  }
});
