import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-tiles weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    padding: "var(--weft-space-xs)",
    width: "100%",
    "justify-content": "center"
  },
  "aria-hidden": "true"
};
import GhostTile from "./GhostTile.js";
export default _defineComponent({
  __name: "GhostTiles",
  props: {
    mark: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(GhostTile, { mark: "" }),
        _createVNode(GhostTile, {
          mark: props.mark
        }, null, 8, ["mark"]),
        _createVNode(GhostTile, { mark: "" })
      ]);
    };
  }
});
