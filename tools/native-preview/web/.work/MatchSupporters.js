import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-coral)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-accent)" }
};
export default _defineComponent({
  __name: "MatchSupporters",
  props: {
    sideA: { type: Boolean, required: false, default: true },
    points: { type: String, required: true },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-match-supporters weft-hstack",
        style: {
          gap: "var(--weft-space-xxs)",
          "padding-inline": "var(--weft-space-xs)",
          height: "28px",
          width: "100%",
          "justify-content": "center"
        },
        "aria-label": props.label,
        role: "group"
      }, [
        !props.sideA ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
          _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createElementVNode("span", _hoisted_2, _toDisplayString(props.points), 1)
        ], 64)) : _createCommentVNode("v-if", true),
        _renderSlot(_ctx.$slots, "default"),
        props.sideA ? (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.points), 1),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
        ], 64)) : _createCommentVNode("v-if", true)
      ], 8, _hoisted_1);
    };
  }
});
