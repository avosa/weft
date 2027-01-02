import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-post-settings-body weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-md)",
    width: "100%"
  }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-danger)" }
};
export default _defineComponent({
  __name: "PostSettingsBody",
  props: {
    note: { type: String, required: true },
    failed: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.note), 1),
        _renderSlot(_ctx.$slots, "options"),
        props.failed !== "" ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.failed), 1)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
