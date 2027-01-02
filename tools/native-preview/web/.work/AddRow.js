import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    width: "100%",
    height: "40px",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-md)",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-irisDeep)",
    "--weft-line-limit": 1
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "AddRow",
  props: {
    word: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-add-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.word
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: "plus",
            tint: "var(--weft-color-accent)",
            size: 13
          }),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.word), 1)
        ])
      ], 8, _hoisted_1);
    };
  }
});
