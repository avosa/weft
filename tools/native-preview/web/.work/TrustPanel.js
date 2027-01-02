import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-trust-panel weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-xxs)",
    padding: "var(--weft-space-sm)",
    width: "100%"
  }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", "font-weight": 700, color: "var(--weft-color-fg)" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const _hoisted_4 = {
  key: 1,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
export default _defineComponent({
  __name: "TrustPanel",
  props: {
    said: { type: String, required: true },
    vouchedBy: { type: String, required: false, default: "" },
    category: { type: String, required: false, default: "" },
    issued: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.said), 1),
        !(props.vouchedBy.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.vouchedBy), 1)) : _createCommentVNode("v-if", true),
        !(props.category.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.category), 1)) : _createCommentVNode("v-if", true),
        _createElementVNode("span", _hoisted_5, _toDisplayString(props.issued), 1)
      ]);
    };
  }
});
