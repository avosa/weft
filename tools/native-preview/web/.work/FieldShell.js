import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = {
  class: "weft-field-shell weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_2 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-none)",
    padding: "var(--weft-space-md)",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-md)",
    width: "100%"
  }
};
export default _defineComponent({
  __name: "FieldShell",
  props: {
    label: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        !(props.label.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_2, _toDisplayString(props.label), 1)) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_3, [
          _renderSlot(_ctx.$slots, "default")
        ])
      ]);
    };
  }
});
