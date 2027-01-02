import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-quiet-note weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-xxs)",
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
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 600, color: "var(--weft-color-accent)" }
};
export default _defineComponent({
  __name: "QuietNote",
  props: {
    said: { type: String, required: true },
    also: { type: String, required: false, default: "" },
    act: { type: String, required: false, default: "" }
  },
  emits: ["act"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.said), 1),
        props.also !== "" ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.also), 1)) : _createCommentVNode("v-if", true),
        props.act !== "" ? (_openBlock(), _createElementBlock("button", {
          key: 1,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("act")),
          "aria-label": props.act
        }, [
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.act), 1)
        ], 8, _hoisted_4)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
