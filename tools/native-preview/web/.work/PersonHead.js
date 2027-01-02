import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-headline)",
    "font-weight": 800,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  },
  role: "heading",
  "aria-level": "2"
};
import CountMark from "./CountMark.js";
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PersonHead",
  props: {
    name: { type: String, required: true },
    label: { type: String, required: true },
    coins: { type: String, required: false, default: "" },
    opens: { type: Boolean, required: false, default: false }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-person-head weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(WeftPersonFace, {
            name: props.name,
            size: 56
          }, null, 8, ["name"]),
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.name), 1),
            !(props.coins.length === 0) ? (_openBlock(), _createBlock(CountMark, {
              key: 0,
              mark: "coins",
              value: props.coins,
              tint: "var(--weft-color-warning)"
            }, null, 8, ["value"])) : _createCommentVNode("v-if", true)
          ]),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          props.opens ? (_openBlock(), _createBlock(Icon, {
            key: 0,
            name: "chevron-right",
            tint: "var(--weft-color-fgSubtle)"
          })) : _createCommentVNode("v-if", true)
        ])
      ], 8, _hoisted_1);
    };
  }
});
