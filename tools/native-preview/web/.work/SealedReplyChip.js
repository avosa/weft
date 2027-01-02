import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    "padding-inline-start": "var(--weft-space-xxs)",
    "padding-inline-end": "var(--weft-space-xs)",
    height: "30px",
    width: "100%",
    "max-width": "160px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    "--weft-line-limit": 1,
    color: "var(--weft-color-onAccent)"
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-micro)",
    "font-weight": 800,
    color: "var(--weft-color-ink)",
    padding: "var(--weft-space-xxs)",
    background: "var(--weft-color-onMedia)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const GossMark = { name: "GossMark", render: () => null };
export default _defineComponent({
  __name: "SealedReplyChip",
  props: {
    name: { type: String, required: true },
    waiting: { type: Number, required: false, default: 1 },
    label: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-sealed-reply-chip weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(GossMark),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.name), 1),
          props.waiting > 1 ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(String(props.waiting)), 1)) : _createCommentVNode("v-if", true)
        ])
      ], 8, _hoisted_1);
    };
  }
});
