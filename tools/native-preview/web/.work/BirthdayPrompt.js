import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = {
  class: "weft-birthday-prompt weft-vstack",
  style: { gap: "var(--weft-space-md)", padding: "var(--weft-space-lg)", width: "100%" }
};
const _hoisted_2 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fgMuted)", "text-align": "center" }
};
const _hoisted_3 = {
  key: 1,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-danger)", "text-align": "center" }
};
export default _defineComponent({
  __name: "BirthdayPrompt",
  props: {
    why: { type: String, required: false, default: "" },
    problem: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        !(props.why.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_2, _toDisplayString(props.why), 1)) : _createCommentVNode("v-if", true),
        _renderSlot(_ctx.$slots, "row"),
        !(props.problem.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.problem), 1)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
