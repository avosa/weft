import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, unref as _unref, createVNode as _createVNode, toDisplayString as _toDisplayString, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-tile-foot weft-zstack",
  style: { "align-items": "flex-start", "justify-content": "flex-end", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)", padding: "var(--weft-space-xs)" }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onAccent)",
    "--weft-line-limit": 1
  }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onAccent)",
    "--weft-line-limit": 1
  }
};
import { t } from "./i18n.ts";
const PlayMark = { name: "PlayMark", render: () => null };
const PlayingMark = { name: "PlayingMark", render: () => null };
const WeftNameWithMark = { name: "WeftNameWithMark", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "TileFoot",
  props: {
    authorId: { type: [String, null], required: false },
    authorName: { type: [String, null], required: false },
    playing: { type: Boolean, required: false, default: false },
    seen: { type: Boolean, required: false, default: false },
    loves: { type: String, required: true },
    views: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _cache[0] || (_cache[0] = _createElementVNode("div", {
          class: "weft-zstack",
          style: { width: "100%", background: "var(--weft-gradient-scrim)" }
        }, [
          _createElementVNode("div", { class: "weft-spacer" })
        ], -1)),
        _createElementVNode("div", _hoisted_2, [
          props.authorName !== undefined ? (_openBlock(), _createBlock(WeftNameWithMark, {
            key: 0,
            accountId: props.authorId,
            text: props.authorName,
            tint: "var(--weft-color-onAccent)"
          }, null, 8, ["accountId", "text"])) : _createCommentVNode("v-if", true),
          _createElementVNode("div", _hoisted_3, [
            props.playing ? (_openBlock(), _createBlock(PlayingMark, {
              key: 0,
              "aria-label": _unref(t)("feed.now.playing")
            }, null, 8, ["aria-label"])) : props.seen ? (_openBlock(), _createBlock(Icon, {
              key: 1,
              name: "check",
              tint: "var(--weft-color-onAccent)",
              "aria-label": _unref(t)("feed.seen")
            }, null, 8, ["aria-label"])) : _createCommentVNode("v-if", true),
            _createElementVNode("div", _hoisted_4, [
              _createVNode(Icon, {
                name: "heart-fill",
                tint: "var(--weft-color-onAccent)",
                size: 13
              }),
              _createElementVNode("span", _hoisted_5, _toDisplayString(props.loves), 1)
            ]),
            _createElementVNode("div", _hoisted_6, [
              _createVNode(PlayMark),
              _createElementVNode("span", _hoisted_7, _toDisplayString(props.views), 1)
            ])
          ])
        ])
      ]);
    };
  }
});
