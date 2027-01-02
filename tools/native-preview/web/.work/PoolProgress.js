import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-pool-progress weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)" }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)", "--weft-line-limit": 1 }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", color: "var(--weft-color-fg)" }
};
const _hoisted_8 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
import MoneyMark from "./MoneyMark.js";
import ProgressBar from "./ProgressBar.js";
export default _defineComponent({
  __name: "PoolProgress",
  props: {
    title: { type: String, required: true },
    kind: { type: String, required: true },
    raised: { type: String, required: true },
    against: { type: String, required: true },
    share: { type: Number, required: true },
    progress: { type: String, required: true },
    split: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(MoneyMark, {
            name: props.split ? "divide" : "bolt"
          }, null, 8, ["name"]),
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.title), 1),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.kind), 1)
          ])
        ]),
        _createElementVNode("div", _hoisted_6, [
          _createElementVNode("span", _hoisted_7, _toDisplayString(props.raised), 1),
          _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createElementVNode("span", _hoisted_8, _toDisplayString(props.against), 1)
        ]),
        _createVNode(ProgressBar, {
          share: props.share,
          label: props.progress
        }, null, 8, ["share", "label"]),
        _createElementVNode("span", _hoisted_9, _toDisplayString(props.progress), 1)
      ]);
    };
  }
});
