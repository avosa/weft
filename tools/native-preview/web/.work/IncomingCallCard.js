import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-incoming-call-card weft-vstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-snug)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-onMediaMuted)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-wide)", "padding-top": "var(--weft-space-fine18)" }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-zstack",
  style: {
    width: "62px",
    height: "62px",
    background: "var(--weft-color-coral)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  class: "weft-zstack",
  style: {
    width: "62px",
    height: "62px",
    background: "var(--weft-color-lime)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
import BoundedName from "./BoundedName.js";
const WeftRingFaces = { name: "WeftRingFaces", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "IncomingCallCard",
  props: {
    faceUrls: { type: Array, required: true },
    faceNames: { type: Array, required: false, default: () => [] },
    title: { type: String, required: true },
    sub: { type: String, required: false, default: "" },
    kindLabel: { type: String, required: true },
    video: { type: Boolean, required: false, default: false },
    declineLabel: { type: String, required: true },
    acceptLabel: { type: String, required: true }
  },
  emits: ["decline", "accept"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(WeftRingFaces, {
          urls: props.faceUrls,
          names: props.faceNames
        }, null, 8, ["urls", "names"]),
        _createVNode(BoundedName, {
          text: props.title,
          tint: "var(--weft-color-onMedia)",
          style: "var(--weft-type-title)"
        }, null, 8, ["text"]),
        !(props.sub.length === 0) ? (_openBlock(), _createBlock(BoundedName, {
          key: 0,
          text: props.sub,
          tint: "var(--weft-color-onMediaMuted)",
          style: "var(--weft-type-callout)"
        }, null, 8, ["text"])) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: props.video ? "video" : "phone",
            tint: "var(--weft-color-onMediaMuted)",
            size: 13
          }, null, 8, ["name"]),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.kindLabel), 1)
        ]),
        _createElementVNode("div", _hoisted_4, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("decline")),
            "aria-label": props.declineLabel
          }, [
            _createElementVNode("div", _hoisted_6, [
              _createVNode(Icon, {
                name: "phone-down",
                tint: "var(--weft-color-ink)",
                size: 13
              })
            ])
          ], 8, _hoisted_5),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("accept")),
            "aria-label": props.acceptLabel
          }, [
            _createElementVNode("div", _hoisted_8, [
              _createVNode(Icon, {
                name: props.video ? "video" : "phone",
                tint: "var(--weft-color-ink)",
                size: 13
              }, null, 8, ["name"])
            ])
          ], 8, _hoisted_7)
        ])
      ]);
    };
  }
});
