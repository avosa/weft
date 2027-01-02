import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, withCtx as _withCtx, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-quality-pick weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
import PickStrip from "./PickStrip.js";
import PickWord from "./PickWord.js";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "QualityPick",
  props: {
    quality: { type: String, required: true },
    autoWord: { type: String, required: true },
    highWord: { type: String, required: true },
    saverWord: { type: String, required: true },
    label: { type: String, required: true }
  },
  emits: ["pick"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(Icon, {
          name: "gauge",
          tint: "var(--weft-color-fg)",
          size: 22
        }),
        _createVNode(PickStrip, {
          label: props.label,
          style: { flex: "1 1 0%", "min-width": "0" }
        }, {
          default: _withCtx(() => [
            _createVNode(PickWord, {
              word: props.autoWord,
              on: props.quality === "auto",
              even: true,
              onTap: _cache[0] || (_cache[0] = ($event) => emit("pick", "auto"))
            }, null, 8, ["word", "on"]),
            _createVNode(PickWord, {
              word: props.highWord,
              on: props.quality === "high",
              even: true,
              onTap: _cache[1] || (_cache[1] = ($event) => emit("pick", "high"))
            }, null, 8, ["word", "on"]),
            _createVNode(PickWord, {
              word: props.saverWord,
              on: props.quality === "saver",
              even: true,
              onTap: _cache[2] || (_cache[2] = ($event) => emit("pick", "saver"))
            }, null, 8, ["word", "on"])
          ]),
          _: 1
        }, 8, ["label"])
      ]);
    };
  }
});
