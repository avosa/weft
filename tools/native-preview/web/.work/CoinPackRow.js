import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-inline": "var(--weft-space-sm)",
    height: "56px",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-md)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", "font-weight": 800, color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-progress",
  viewBox: "0 0 24 24",
  role: "progressbar",
  style: { color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 800,
    color: "var(--weft-color-onAccent)",
    "padding-inline": "var(--weft-space-md)",
    height: "34px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const WeftCoinMark = { name: "WeftCoinMark", render: () => null };
export default _defineComponent({
  __name: "CoinPackRow",
  props: {
    coins: { type: String, required: true },
    price: { type: String, required: false, default: "" },
    busy: { type: Boolean, required: false, default: false },
    label: { type: String, required: true }
  },
  emits: ["buy"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-coin-pack-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("buy")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(WeftCoinMark),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.coins), 1),
          _cache[2] || (_cache[2] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          props.busy ? (_openBlock(), _createElementBlock("svg", _hoisted_4, [..._cache[1] || (_cache[1] = [
            _createElementVNode("circle", {
              cx: "12",
              cy: "12",
              r: "10",
              fill: "none",
              stroke: "currentColor",
              "stroke-width": "2",
              "stroke-linecap": "round",
              "stroke-dasharray": "47.1 15.7",
              "vector-effect": "non-scaling-stroke"
            }, null, -1)
          ])])) : (_openBlock(), _createElementBlock("span", _hoisted_5, _toDisplayString(props.price), 1))
        ])
      ], 8, _hoisted_1);
    };
  }
});
