subshader "Mig29_cockpit_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mig29/mig29_Cockpit";
}
subshader "Mig29_cockpit_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular true;
	transparent true;
	twosided true;
	depthWrite false;
	envmap true;
	texture "texture/Vehicle/Mig29/mig29_Cockpit";
}
subshader "Mig29_cockpit_Material2" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular true;
	transparent true;
	twosided true;
	depthWrite false;
	envmap true;
	texture "texture/Vehicle/Mig29/mig29_Cockpit";
}
