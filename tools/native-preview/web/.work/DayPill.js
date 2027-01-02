import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    "padding-inline": "var(--weft-space-sm)",
    height: "32px",
    background: "var(--weft-color-surface)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", "font-weight": 500, color: "var(--weft-color-fg)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "DayPill",
  props: {
    word: { type: String, required: true },
    mark: { type: String, required: false, default: "" },
    label: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-day-pill weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          !(props.mark.length === 0) ? (_openBlock(), _createBlock(Icon, {
            key: 0,
            name: props.mark,
            tint: "var(--weft-color-accent)"
          }, null, 8, ["name"])) : _createCommentVNode("v-if", true),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.word), 1)
        ])
      ], 8, _hoisted_1);
    };
  }
});
