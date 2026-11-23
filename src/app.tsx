import { useState, useEffect } from "react";
import { invoke, Channel } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Container from "react-bootstrap/Container";
import Alert from "react-bootstrap/Alert";

import Row from "react-bootstrap/Row";
import Col from "react-bootstrap/Col";
import Button from "react-bootstrap/Button";
import Modal from "react-bootstrap/Modal";

interface MP3Info {
  path: string;
}

interface Info {
  name: string;
  age: number;
}
interface CommandError {
  kind: "NotFound" | "DatabaseError";
  message: string;
}

function App() {
  const [file, setFile] = useState("");
  const [info, setInfo] = useState("");
  async function openFile() {
    await invoke<string>("open_file");
  }
  async function getInfo(): Info {
    await invoke<string>("get_info");
  }
  async function setupListeners() {
    const isMounted = [];

    const unlistenFileSelected = await listen<string>(
      "file-selected",
      (event) => {
        isMounted.push(unlistenFileSelected);
        setFile(event.payload);
      },
    );
    const unlistenGetInfo = await listen<Info>("info-sent", (event) => {
      isMounted.push(unlistenGetInfo);
      console.log({ event });
      setFile(event.payload);
    });
    return isMounted
  }
  useEffect(() => {
    setupListeners().then(fns => fns.map(fn => fn()))
  });
  return (
    <Container>
      <Row>
        <Col>
          <Modal.Dialog>
            <Modal.Header
              closeButton
              onHide={() => {
                setFile("");
              }}
            >
              <Modal.Title>Open File</Modal.Title>
            </Modal.Header>

            <Modal.Body>
              <Button
                variant="danger"
                onClick={(e) => {
                  e.preventDefault();
                  openFile();
                }}
                type="button"
              >
                Open File
              </Button>
            </Modal.Body>

            {file?.length > 0 && (
              <Modal.Footer>
                <Alert key="light" variant="light">
                  {file}
                </Alert>
              </Modal.Footer>
            )}
          </Modal.Dialog>
        </Col>
      </Row>
      <Row>
        <Col>
          <Button
            variant="info"
            onClick={async (e) => {
              e.preventDefault();
              let info = await getInfo();
              console.log({ info });
              setInfo(info);
            }}
            type="button"
          >
            Get Info
          </Button>
        </Col>
      </Row>
    </Container>
  );
}

export default App;
