import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-recap-stats weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-hair)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-largeTitle)",
    "font-weight": 800,
    "letter-spacing": "-0.8px",
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_5 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-hair)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_6 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-largeTitle)",
    "font-weight": 800,
    "letter-spacing": "-0.8px",
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_7 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_8 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-hair)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_9 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-largeTitle)",
    "font-weight": 800,
    "letter-spacing": "-0.8px",
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_10 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-irisPale)" }
};
export default _defineComponent({
  __name: "RecapStats",
  props: {
    gifts: { type: String, required: true },
    giftsLabel: { type: String, required: true },
    crowd: { type: String, required: true },
    crowdLabel: { type: String, required: true },
    league: { type: String, required: true },
    leagueLabel: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.gifts), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.giftsLabel), 1)
        ]),
        _createElementVNode("div", _hoisted_5, [
          _createElementVNode("span", _hoisted_6, _toDisplayString(props.crowd), 1),
          _createElementVNode("span", _hoisted_7, _toDisplayString(props.crowdLabel), 1)
        ]),
        _createElementVNode("div", _hoisted_8, [
          _createElementVNode("span", _hoisted_9, _toDisplayString(props.league), 1),
          _createElementVNode("span", _hoisted_10, _toDisplayString(props.leagueLabel), 1)
        ])
      ]);
    };
  }
});
