import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
import Petal from "./Petal.js";
const WeftBrandMark = { name: "WeftBrandMark", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "BrandBloom",
  props: {
    across: { type: Number, required: false, default: 48 },
    reach: { type: Number, required: false, default: 0.46 }
  },
  setup(__props) {
    const props = __props;
    const open = useWeftLoop("var(--weft-duration-pulse)", "back");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-brand-bloom weft-zstack",
        style: _normalizeStyle({ width: `${props.across}px`, height: `${props.across}px` }),
        "aria-hidden": "true"
      }, [
        _createVNode(Petal, {
          across: props.across,
          open: _unref(open),
          turn: 0
        }, null, 8, ["across", "open"]),
        _createVNode(Petal, {
          across: props.across,
          open: _unref(open),
          turn: 60
        }, null, 8, ["across", "open"]),
        _createVNode(Petal, {
          across: props.across,
          open: _unref(open),
          turn: 120
        }, null, 8, ["across", "open"]),
        _createVNode(Petal, {
          across: props.across,
          open: _unref(open),
          turn: 180
        }, null, 8, ["across", "open"]),
        _createVNode(Petal, {
          across: props.across,
          open: _unref(open),
          turn: 240
        }, null, 8, ["across", "open"]),
        _createVNode(Petal, {
          across: props.across,
          open: _unref(open),
          turn: 300
        }, null, 8, ["across", "open"]),
        _createVNode(WeftBrandMark, {
          across: props.across * 0.54,
          style: { "box-shadow": "0 4px 12px var(--weft-color-accentGlow)" }
        }, null, 8, ["across"])
      ], 4);
    };
  }
});
