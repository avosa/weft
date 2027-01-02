import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, withCtx as _withCtx, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-none)" }
};
const _hoisted_2 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    "--weft-line-limit": 1,
    color: "var(--weft-color-onMedia)"
  }
};
const _hoisted_3 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    "--weft-line-limit": 1,
    color: "var(--weft-color-onMedia)",
    width: "100%",
    "max-width": "200px",
    "text-align": "center"
  }
};
const _hoisted_4 = ["aria-label"];
const WeftGlassCapsule = { name: "WeftGlassCapsule", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SoundPill",
  props: {
    song: { type: String, required: false, default: "" },
    invitation: { type: String, required: true },
    takeOffWord: { type: String, required: true }
  },
  emits: ["open", "takeOff"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createBlock(WeftGlassCapsule, {
        class: "weft-sound-pill",
        overMedia: true
      }, {
        default: _withCtx(() => [
          _createElementVNode("div", _hoisted_1, [
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[0] || (_cache[0] = ($event) => emit("open"))
            }, [
              _createElementVNode("div", {
                class: "weft-hstack",
                style: _normalizeStyle({
                  gap: "var(--weft-space-xs)",
                  "padding-block": "var(--weft-space-fine11)",
                  "padding-inline-start": "var(--weft-space-sm)",
                  "padding-inline-end": props.song.length === 0 ? "var(--weft-space-sm)" : "var(--weft-space-xs)"
                })
              }, [
                _createVNode(Icon, {
                  name: "music",
                  tint: "var(--weft-color-onMedia)",
                  size: 13
                }),
                props.song.length === 0 ? (_openBlock(), _createElementBlock("span", _hoisted_2, _toDisplayString(props.invitation), 1)) : (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.song), 1))
              ], 4)
            ]),
            !(props.song.length === 0) ? (_openBlock(), _createElementBlock("button", {
              key: 0,
              class: "weft-button",
              type: "button",
              onClick: _cache[1] || (_cache[1] = ($event) => emit("takeOff")),
              "aria-label": props.takeOffWord
            }, [
              _createVNode(Icon, {
                name: "x",
                tint: "var(--weft-color-onMedia)",
                style: { width: "44px", height: "44px" }
              })
            ], 8, _hoisted_4)) : _createCommentVNode("v-if", true)
          ])
        ]),
        _: 1
      });
    };
  }
});
