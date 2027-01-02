import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-league-receipt weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-hero)",
    "font-weight": 800,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-body)",
    color: "var(--weft-color-fgMuted)",
    "padding-top": "var(--weft-space-xs)",
    "padding-bottom": "var(--weft-space-lg)"
  }
};
const _hoisted_4 = {
  class: "weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-xxs)",
    width: "100%",
    "padding-top": "var(--weft-space-lg)"
  }
};
const _hoisted_5 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
const _hoisted_6 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-headline)",
    color: "var(--weft-color-fg)",
    "align-items": "flex-start",
    flex: "1 1 0%",
    "min-width": "0",
    "text-align": "center"
  }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-headline)",
    color: "var(--weft-color-warning)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_8 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fgMuted)" }
};
import ReceiptPart from "./ReceiptPart.js";
export default _defineComponent({
  __name: "LeagueReceipt",
  props: {
    total: { type: String, required: true },
    line: { type: String, required: true },
    resultTitle: { type: String, required: true },
    resultValue: { type: String, required: true },
    resultOf: { type: String, required: true },
    resultLine: { type: String, required: true },
    resultFill: { type: Number, required: false, default: 0 },
    closeTitle: { type: String, required: true },
    closeValue: { type: String, required: true },
    closeOf: { type: String, required: true },
    closeLine: { type: String, required: true },
    closeFill: { type: Number, required: false, default: 0 },
    turnoutTitle: { type: String, required: true },
    turnoutValue: { type: String, required: true },
    turnoutOf: { type: String, required: true },
    turnoutLine: { type: String, required: true },
    turnoutFill: { type: Number, required: false, default: 0 },
    opponentTitle: { type: String, required: true },
    opponentValue: { type: String, required: true },
    opponentOf: { type: String, required: true },
    opponentLine: { type: String, required: true },
    opponentFill: { type: Number, required: false, default: 0 },
    coinsTitle: { type: String, required: true },
    coinsValue: { type: String, required: true },
    coinsLine: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.total), 1),
        _createElementVNode("span", _hoisted_3, _toDisplayString(props.line), 1),
        _createVNode(ReceiptPart, {
          title: props.resultTitle,
          value: props.resultValue,
          of: props.resultOf,
          line: props.resultLine,
          weight: 1,
          fill: props.resultFill
        }, null, 8, ["title", "value", "of", "line", "fill"]),
        _createVNode(ReceiptPart, {
          title: props.closeTitle,
          value: props.closeValue,
          of: props.closeOf,
          line: props.closeLine,
          weight: 0.375,
          fill: props.closeFill
        }, null, 8, ["title", "value", "of", "line", "fill"]),
        _createVNode(ReceiptPart, {
          title: props.turnoutTitle,
          value: props.turnoutValue,
          of: props.turnoutOf,
          line: props.turnoutLine,
          weight: 0.625,
          fill: props.turnoutFill
        }, null, 8, ["title", "value", "of", "line", "fill"]),
        _createVNode(ReceiptPart, {
          title: props.opponentTitle,
          value: props.opponentValue,
          of: props.opponentOf,
          line: props.opponentLine,
          weight: 0.5,
          fill: props.opponentFill
        }, null, 8, ["title", "value", "of", "line", "fill"]),
        _createElementVNode("div", _hoisted_4, [
          _createElementVNode("div", _hoisted_5, [
            _createElementVNode("span", _hoisted_6, _toDisplayString(props.coinsTitle), 1),
            _createElementVNode("span", _hoisted_7, _toDisplayString(props.coinsValue), 1)
          ]),
          _createElementVNode("span", _hoisted_8, _toDisplayString(props.coinsLine), 1)
        ])
      ]);
    };
  }
});
