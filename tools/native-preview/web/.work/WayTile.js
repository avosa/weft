import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock } from "vue";
const _hoisted_1 = { class: "weft-way-tile weft-zstack" };
const _hoisted_2 = ["aria-label"];
import WayTileFace from "./WayTileFace.js";
export default _defineComponent({
  __name: "WayTile",
  props: {
    word: { type: String, required: true },
    mark: { type: String, required: true },
    acts: { type: Boolean, required: false, default: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.acts ? (_openBlock(), _createElementBlock("button", {
          key: 0,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
          "aria-label": props.word
        }, [
          _createVNode(WayTileFace, {
            word: props.word,
            mark: props.mark
          }, null, 8, ["word", "mark"])
        ], 8, _hoisted_2)) : (_openBlock(), _createBlock(WayTileFace, {
          key: 1,
          word: props.word,
          mark: props.mark
        }, null, 8, ["word", "mark"]))
      ]);
    };
  }
});
