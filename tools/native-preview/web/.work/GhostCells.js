import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, createElementVNode as _createElementVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-cells weft-vstack",
  style: { width: "100%" },
  "aria-hidden": "true"
};
const _hoisted_2 = {
  key: 1,
  class: "weft-scroll weft-scroll-across"
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)" }
};
const _hoisted_4 = {
  key: 2,
  class: "weft-scroll weft-scroll-across"
};
const _hoisted_5 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)" }
};
const _hoisted_6 = {
  key: 3,
  class: "weft-scroll weft-scroll-across"
};
const _hoisted_7 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)" }
};
import GhostCard from "./GhostCard.js";
import GhostDisc from "./GhostDisc.js";
import GhostFace from "./GhostFace.js";
import GhostStrip from "./GhostStrip.js";
import GhostTiles from "./GhostTiles.js";
export default _defineComponent({
  __name: "GhostCells",
  props: {
    mark: { type: String, required: true },
    shape: { type: String, required: false, default: "tiles" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.shape === "strip" ? (_openBlock(), _createBlock(GhostStrip, {
          key: 0,
          mark: props.mark
        }, null, 8, ["mark"])) : props.shape === "fan" ? (_openBlock(), _createElementBlock("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            _createVNode(GhostCard),
            _createVNode(GhostCard, {
              mark: props.mark
            }, null, 8, ["mark"]),
            _createVNode(GhostCard)
          ])
        ])) : props.shape === "discs" ? (_openBlock(), _createElementBlock("div", _hoisted_4, [
          _createElementVNode("div", _hoisted_5, [
            _createVNode(GhostDisc),
            _createVNode(GhostDisc, {
              mark: props.mark
            }, null, 8, ["mark"]),
            _createVNode(GhostDisc)
          ])
        ])) : props.shape === "faces" ? (_openBlock(), _createElementBlock("div", _hoisted_6, [
          _createElementVNode("div", _hoisted_7, [
            _createVNode(GhostFace),
            _createVNode(GhostFace, {
              mark: props.mark
            }, null, 8, ["mark"]),
            _createVNode(GhostFace)
          ])
        ])) : (_openBlock(), _createBlock(GhostTiles, {
          key: 4,
          mark: props.mark
        }, null, 8, ["mark"]))
      ]);
    };
  }
});
