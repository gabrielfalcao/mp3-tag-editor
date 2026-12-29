import { useState, useEffect, useCallback, useRef } from "react";
import { useNavigate } from "react-router";
import { invoke, Channel } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Container from "react-bootstrap/Container";
import Alert from "react-bootstrap/Alert";
import Form from "react-bootstrap/Form";
import Row from "react-bootstrap/Row";
import Image from "react-bootstrap/Image";
import Col from "react-bootstrap/Col";
import Button from "react-bootstrap/Button";
import Modal from "react-bootstrap/Modal";
import ButtonGroup from "react-bootstrap/ButtonGroup";
import logo from "./logo.png";
import { TrayIcon } from "@tauri-apps/api/tray";
import TempAlert from "./temp-alert";

interface MP3Info {
  title: string;
  album: string;
  album_artist: string | null;
  artist: string;

  cover: Uint8Array;
  cover_description: string | null;
  cover_mime_type: string | null;

  filename: string;
  location: string;
  path: string;
}

interface CommandError {
  kind: "NotFound" | "DatabaseError";
  message: string;
}
export type AlertVariants =
  | "info"
  | "primary"
  | "secondary"
  | "danger"
  | "warning"
  | "light"
  | "dark"
  | "success";

function App() {
  const [showAlert, setShowAlert] = useState(false);
  const [changed, setChanged] = useState(false);
  const [alertMessage, setAlertMessage] = useState("");
  const [alertVariant, setAlertVariant] = useState<AlertVariants>("info");
  const [file, setFile] = useState("");
  const [info, setInfoInternal] = useState<MP3Info>(null);
  const [coverImage, setCoverImage] = useState("");
  const navigate = useNavigate();
  function displayAlert(message: string, variant: AlertVariants = "success") {
    setAlertVariant(variant);
    setAlertMessage(message);
    setShowAlert(true);
  }
  function coverBytesToBase64DataUrl(data: Uint8Array, mimeType: string) {
    if (!data) {
      return;
    }
    const cover = new Uint8Array(data);

    const b64 = cover.toBase64();
    const dataUrl = `data:${mimeType};base64,${b64}`;
    console.log({ cover, info, mimeType, dataUrl, b64 });
    return dataUrl;
  }

  function setInfo(info: MP3Info) {
    setInfoInternal(info);
    setChanged(true);
  }
  async function openFile() {
    try {
      const info = await invoke<MP3Info>("open_file");
      setInfoInternal(info);
      setChanged(false);
      console.log({ info });
    } catch (e) {
      console.error(e);
    }
  }
  async function openCoverFile() {
    let tags = await invoke<MP3Info>("open_cover_file", { tags: info });
    setInfo(tags);
    console.log({ info, tags });
  }
  async function saveFile() {
    if (!info?.title || !info.album || !info.artist) {
      displayAlert(`cannot save: missing title, album or artist`, "danger");
      return;
    }
    const tags = await invoke<MP3Info>("save_file", { info });
    setInfoInternal(tags);
    setChanged(false);
    displayAlert(`file saved!`, "success");
  }
  async function getInfo() {
    let info = await invoke<MP3Info>("get_info");
    setInfoInternal(info);
    console.log({ info });
  }
  const noInfoSet = info === null;
  const hasInfo = !noInfoSet;
  console.log("render starting");

  return (
    <>
      <Container>
        <TempAlert
          message={alertMessage}
          variant={alertVariant}
          show={showAlert}
          timeout={3000}
        />

        <Row>
          <Col md={4}>
            <center>
              <Row>
                <Col>
                  <h1>The Simplest ID3 Editor</h1>
                  <Button
                    size="sm"
                    variant="link"
                    onClick={(e) => {
                      e.preventDefault();
                      navigate("/about");
                    }}
                    type="button"
                  >
                    About this App
                  </Button>
                </Col>
              </Row>
            </center>
            <center>
              <Row>
                <Col>
                  <Image src={logo} width="300" height="300" />
                </Col>
              </Row>
              <Row>
                <Col>
                  <Button
                    size="sm"
                    variant="warning"
                    onClick={(e) => {
                      e.preventDefault();
                      openFile();
                    }}
                    type="button"
                  >
                    Open MP3 File
                  </Button>
                </Col>
              </Row>
            </center>
          </Col>
          <Col md={8}>
            <Form>
              <Row>
                <Col>
                  <Form.Group className="mb-3" controlId="title-name">
                    <Form.Label>Location</Form.Label>
                    <Form.Control
                      type="text"
                      size="sm"
                      readOnly
                      defaultValue={info?.path}
                    />
                  </Form.Group>
                  <Form.Group className="mb-3" controlId="title-name">
                    <Form.Label>Filename</Form.Label>
                    <Form.Control
                      type="text"
                      size="sm"
                      readOnly
                      defaultValue={info?.filename}
                    />
                  </Form.Group>
                </Col>
              </Row>
              <Row>
                <Col md={8}>
                  <Form.Group className="mb-3" controlId="title-name">
                    <Form.Label>
                      Title{" "}
                      {info?.title ? null : info?.location ? (
                        <Button
                          variant="link"
                          onClick={(e) => {
                            setInfo({
                              ...info,
                              title: info?.filename.split(".mp3")[0],
                            });
                          }}
                          size="sm"
                        >
                          Fill from filename
                        </Button>
                      ) : null}
                    </Form.Label>
                    <Form.Control
                      type="text"
                      size="sm"
                      disabled={noInfoSet}
                      placeholder="Unknown Title"
                      value={info?.title ?? ""}
                      onChange={(e) => {
                        setInfo({ ...info, title: e.target.value });
                      }}
                    />
                  </Form.Group>

                  <Form.Group className="mb-3" controlId="artist-name">
                    <Form.Label>Artist</Form.Label>
                    <Form.Control
                      type="text"
                      size="sm"
                      disabled={noInfoSet}
                      placeholder="Unknown Artist"
                      value={info?.artist ?? ""}
                      onChange={(e) => {
                        setInfo({ ...info, artist: e.target.value });
                      }}
                    />
                  </Form.Group>

                  <Form.Group className="mb-3" controlId="album-name">
                    <Form.Label>Album</Form.Label>
                    <Form.Control
                      type="text"
                      size="sm"
                      disabled={noInfoSet}
                      placeholder="Unknown Album"
                      onChange={(e) => {
                        setInfo({ ...info, album: e.target.value });
                      }}
                      value={info?.album ?? ""}
                    />
                  </Form.Group>

                  <Form.Group className="mb-3" controlId="album-artist-name">
                    <Form.Label>Album Artist</Form.Label>
                    <Form.Control
                      type="text"
                      size="sm"
                      placeholder="Unknown Album Artist"
                      disabled={noInfoSet}
                      value={info?.album_artist ?? ""}
                      onChange={(e) => {
                        setInfo({ ...info, album_artist: e.target.value });
                      }}
                    />
                  </Form.Group>
                  <Button
                    size="sm"

                    variant="success"
                    type="button"
                    disabled={noInfoSet || !changed}
                    onClick={(e) => {
                      e.preventDefault();
                      saveFile();
                    }}
                  >
                    Save Changes
                  </Button>
                </Col>
                <Col md={4}>
                  {hasInfo ? (
                    <center>
                      {info?.cover.length > 0 ? (
                        <Image
                          src={coverBytesToBase64DataUrl(
                            info?.cover,
                            info?.cover_mime_type,
                          )}
                          thumbnail
                          onClick={(e) => {
                            e.preventDefault();
                            openCoverFile();
                          }}
                        />
                      ) : null}
                      <Button
                        size="sm"
                        disabled={noInfoSet}
                        variant={
                          info?.cover?.length > 0 ? "warning" : "success"
                        }
                        onClick={(e) => {
                          e.preventDefault();
                          openCoverFile();
                        }}
                        type="button"
                      >
                        {info?.cover.length > 0 ? "Change" : "Set"} Cover Image
                      </Button>
                      {info?.cover.length ? (
                        <Button
                          size="sm"
                          variant="danger"
                          onClick={(e) => {
                            setInfo({ ...info, cover: new Uint8Array([]), cover_mime_type: null });
                            setCoverImage("");
                          }}
                        >
                          Remove Cover Image
                        </Button>
                      ) : null}
                    </center>
                  ) : null}
                </Col>
              </Row>
            </Form>
          </Col>
        </Row>
      </Container>
    </>
  );
}

export default App;
