import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-league-hero weft-hstack",
  style: { "align-items": "center", gap: "var(--weft-space-lg)", width: "100%", "justify-content": "center" },
  role: "group"
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-fine7)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-hero)", color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-body)", "font-weight": 400, color: "var(--weft-color-irisPale)" }
};
const LeagueCrest = { name: "LeagueCrest", render: () => null };
export default _defineComponent({
  __name: "LeagueHero",
  props: {
    code: { type: String, required: true },
    line: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(LeagueCrest, {
          code: props.code,
          size: 96
        }, null, 8, ["code"]),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.code), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.line), 1)
        ])
      ]);
    };
  }
});
