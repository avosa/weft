import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, withCtx as _withCtx } from "vue";
const _hoisted_1 = ["aria-label"];
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const WeftGlassCapsule = { name: "WeftGlassCapsule", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "RepostPill",
  props: {
    name: { type: String, required: true },
    word: { type: String, required: true },
    when: { type: String, required: true },
    label: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    own: { type: Boolean, required: false, default: false },
    tile: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-repost-pill weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createVNode(WeftGlassCapsule, { overMedia: true }, {
          default: _withCtx(() => [
            _createElementVNode("div", {
              class: "weft-hstack",
              style: _normalizeStyle({
                gap: props.tile ? "var(--weft-space-xxs)" : "var(--weft-space-xs)",
                "padding-inline-start": props.own ? "var(--weft-space-sm)" : "var(--weft-space-xxs)",
                "padding-inline-end": "var(--weft-space-sm)",
                "padding-block": "var(--weft-space-xxs)",
                "box-shadow": "0 1px 4px var(--weft-color-cast)"
              })
            }, [
              props.own ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
                _createVNode(Icon, {
                  name: "repeat",
                  tint: "var(--weft-color-lime)"
                }),
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: props.tile ? "var(--weft-type-micro)" : "var(--weft-type-caption)",
                    "font-weight": 600,
                    color: "var(--weft-color-onMedia)"
                  })
                }, _toDisplayString(props.word), 5),
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: props.tile ? "var(--weft-type-micro)" : "var(--weft-type-caption)",
                    color: "var(--weft-color-onMediaMuted)"
                  })
                }, " · ", 4),
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: props.tile ? "var(--weft-type-micro)" : "var(--weft-type-caption)",
                    "font-weight": 500,
                    color: "var(--weft-color-onMedia)"
                  })
                }, _toDisplayString(props.when), 5)
              ], 64)) : (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
                _createVNode(WeftAvatar, {
                  url: props.photoUrl,
                  name: props.name,
                  size: props.tile ? 20 : 24,
                  ringed: true,
                  ringTint: "var(--weft-color-lime)"
                }, null, 8, ["url", "name", "size"]),
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: props.tile ? "var(--weft-type-micro)" : "var(--weft-type-caption)",
                    "font-weight": 600,
                    color: "var(--weft-color-onMedia)",
                    "--weft-line-limit": 1
                  })
                }, _toDisplayString(props.name), 5),
                _createVNode(Icon, {
                  name: "repeat",
                  tint: "var(--weft-color-lime)"
                })
              ], 64))
            ], 4)
          ]),
          _: 1
        })
      ], 8, _hoisted_1);
    };
  }
});
