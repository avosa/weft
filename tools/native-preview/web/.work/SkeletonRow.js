import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-skeleton-row weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-xs)",
    width: "100%",
    "justify-content": "center"
  },
  "aria-hidden": "true"
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { width: "40px", flex: "none", height: "40px", "justify-content": "center" }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-vstack",
  style: { width: "160px", height: "12px", flex: "none", "justify-content": "center" }
};
const _hoisted_5 = {
  class: "weft-vstack",
  style: { width: "96px", height: "10px", flex: "none", "justify-content": "center" }
};
import Shimmer from "./Shimmer.js";
export default _defineComponent({
  __name: "SkeletonRow",
  setup(__props) {
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Shimmer, { radius: "var(--weft-radius-pill)" })
        ]),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("div", _hoisted_4, [
            _createVNode(Shimmer, { radius: "var(--weft-radius-sm)" })
          ]),
          _createElementVNode("div", _hoisted_5, [
            _createVNode(Shimmer, { radius: "var(--weft-radius-sm)" })
          ])
        ]),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
      ]);
    };
  }
});
