import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = {
  class: "weft-card-header weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-hair)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
export default _defineComponent({
  __name: "CardHeader",
  props: {
    title: { type: String, required: true },
    subtitle: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.title), 1),
          props.subtitle !== "" ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.subtitle), 1)) : _createCommentVNode("v-if", true)
        ]),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _renderSlot(_ctx.$slots, "trailing")
      ]);
    };
  }
});
