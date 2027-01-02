import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-editor-frame weft-vstack",
  style: { gap: "var(--weft-space-none)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-md)",
    "padding-inline": "var(--weft-space-md)",
    "padding-top": "var(--weft-space-md)",
    width: "100%"
  }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-none)", flex: "1 1 0%", "min-height": "0", "justify-content": "center" }
};
export default _defineComponent({
  __name: "EditorFrame",
  props: {
    overMedia: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _renderSlot(_ctx.$slots, "away"),
          _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _renderSlot(_ctx.$slots, "subject"),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _renderSlot(_ctx.$slots, "done")
        ]),
        _createElementVNode("div", _hoisted_3, [
          _renderSlot(_ctx.$slots, "middle")
        ]),
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-md)",
            "padding-block": "var(--weft-space-md)",
            background: props.overMedia ? "var(--weft-color-ink)" : "var(--weft-color-clear)"
          })
        }, [
          _renderSlot(_ctx.$slots, "controls")
        ], 4)
      ]);
    };
  }
});
