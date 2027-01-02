import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-image-album weft-vstack",
  style: { gap: "var(--weft-space-none)", width: "260px", "border-radius": "var(--weft-radius-md)" }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  key: 1,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-hair)", height: "160px", flex: "none" }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  key: 2,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-hair)", height: "200px", flex: "none" }
};
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-hair)" }
};
const _hoisted_9 = ["aria-label"];
const _hoisted_10 = ["aria-label"];
const _hoisted_11 = {
  key: 3,
  class: "weft-vstack",
  style: { gap: "var(--weft-space-hair)", height: "280px", flex: "none", "justify-content": "center" }
};
const _hoisted_12 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-hair)" }
};
const _hoisted_13 = ["aria-label"];
const _hoisted_14 = ["aria-label"];
const _hoisted_15 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-hair)" }
};
const _hoisted_16 = ["aria-label"];
const _hoisted_17 = ["aria-label"];
export default _defineComponent({
  __name: "ImageAlbum",
  props: {
    count: { type: Number, required: true },
    pictureLabel: { type: String, required: false, default: "" },
    aspect: { type: Number, required: false, default: 1.333 }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.count === 1 ? (_openBlock(), _createElementBlock("button", {
          key: 0,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("open", 0)),
          "aria-label": props.pictureLabel
        }, [
          _createElementVNode("div", {
            class: "weft-vstack",
            style: _normalizeStyle({ "aspect-ratio": props.aspect, width: "100%" })
          }, [
            _renderSlot(_ctx.$slots, "default", { index: 0 })
          ], 4)
        ], 8, _hoisted_2)) : props.count === 2 ? (_openBlock(), _createElementBlock("div", _hoisted_3, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("open", 0)),
            "aria-label": props.pictureLabel
          }, [
            _renderSlot(_ctx.$slots, "default", { index: 0 })
          ], 8, _hoisted_4),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[2] || (_cache[2] = ($event) => emit("open", 1)),
            "aria-label": props.pictureLabel
          }, [
            _renderSlot(_ctx.$slots, "default", { index: 1 })
          ], 8, _hoisted_5)
        ])) : props.count === 3 ? (_openBlock(), _createElementBlock("div", _hoisted_6, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[3] || (_cache[3] = ($event) => emit("open", 0)),
            "aria-label": props.pictureLabel
          }, [
            _renderSlot(_ctx.$slots, "default", { index: 0 })
          ], 8, _hoisted_7),
          _createElementVNode("div", _hoisted_8, [
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[4] || (_cache[4] = ($event) => emit("open", 1)),
              "aria-label": props.pictureLabel
            }, [
              _renderSlot(_ctx.$slots, "default", { index: 1 })
            ], 8, _hoisted_9),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[5] || (_cache[5] = ($event) => emit("open", 2)),
              "aria-label": props.pictureLabel
            }, [
              _renderSlot(_ctx.$slots, "default", { index: 2 })
            ], 8, _hoisted_10)
          ])
        ])) : (_openBlock(), _createElementBlock("div", _hoisted_11, [
          _createElementVNode("div", _hoisted_12, [
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[6] || (_cache[6] = ($event) => emit("open", 0)),
              "aria-label": props.pictureLabel
            }, [
              _renderSlot(_ctx.$slots, "default", { index: 0 })
            ], 8, _hoisted_13),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[7] || (_cache[7] = ($event) => emit("open", 1)),
              "aria-label": props.pictureLabel
            }, [
              _renderSlot(_ctx.$slots, "default", { index: 1 })
            ], 8, _hoisted_14)
          ]),
          _createElementVNode("div", _hoisted_15, [
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[8] || (_cache[8] = ($event) => emit("open", 2)),
              "aria-label": props.pictureLabel
            }, [
              _renderSlot(_ctx.$slots, "default", { index: 2 })
            ], 8, _hoisted_16),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[9] || (_cache[9] = ($event) => emit("open", 3)),
              "aria-label": props.pictureLabel
            }, [
              _renderSlot(_ctx.$slots, "default", { index: 3 })
            ], 8, _hoisted_17)
          ])
        ]))
      ]);
    };
  }
});
