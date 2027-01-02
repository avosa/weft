import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, renderSlot as _renderSlot, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString } from "vue";
const _hoisted_1 = {
  class: "weft-replay-strip weft-vstack",
  style: { gap: "var(--weft-space-md)", width: "100%" }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  key: 0,
  class: "weft-vstack",
  style: { gap: "var(--weft-space-sm)" }
};
const _hoisted_4 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    color: "var(--weft-color-fgMuted)",
    "padding-block": "var(--weft-space-xl)"
  }
};
const _hoisted_5 = {
  key: 2,
  class: "weft-scroll"
};
const _hoisted_6 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  class: "weft-zstack",
  style: {
    width: "100%",
    height: "48px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
import GhostLine from "./GhostLine.js";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "ReplayStrip",
  props: {
    ranLabel: { type: String, required: true },
    loading: { type: Boolean, required: false, default: false },
    hasChapters: { type: Boolean, required: false, default: false },
    noneLabel: { type: String, required: true },
    postLabel: { type: String, required: true }
  },
  emits: ["post"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: { "align-items": "flex-start", width: "100%", height: "20px", flex: "none" },
          "aria-label": props.ranLabel
        }, [
          _cache[1] || (_cache[1] = _createElementVNode("div", {
            class: "weft-hstack",
            style: {
              gap: "var(--weft-space-none)",
              width: "100%",
              height: "4px",
              background: "var(--weft-color-surface2)",
              "border-radius": "var(--weft-radius-pill)",
              "justify-content": "center"
            }
          }, [
            _createElementVNode("div", { class: "weft-spacer" })
          ], -1)),
          _renderSlot(_ctx.$slots, "marks")
        ], 8, _hoisted_2),
        props.loading ? (_openBlock(), _createElementBlock("div", _hoisted_3, [
          _createVNode(GhostLine, { share: 0.9 }),
          _createVNode(GhostLine, { share: 0.6 }),
          _createVNode(GhostLine, { share: 0.75 })
        ])) : !props.hasChapters ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.noneLabel), 1)) : (_openBlock(), _createElementBlock("div", _hoisted_5, [
          _createElementVNode("div", _hoisted_6, [
            _renderSlot(_ctx.$slots, "default")
          ])
        ])),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("post")),
          style: { width: "100%" },
          "aria-label": props.postLabel
        }, [
          _createElementVNode("div", _hoisted_8, [
            _createVNode(Icon, {
              name: "share-arrow",
              tint: "var(--weft-color-onAccent)",
              size: 13
            })
          ])
        ], 8, _hoisted_7)
      ]);
    };
  }
});
